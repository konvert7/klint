import { describe, expect, spyOn, test } from "bun:test";
import {
  isTransient,
  npmPublish,
  PUBLISH_ATTEMPTS,
  RETRY_DELAY_MS,
  wait,
} from "../tools/npm-publish";

type Result = { status: number | null; stdout?: string; stderr?: string };

function npmReturning(...results: Result[]) {
  const calls: unknown[][] = [];
  const sleeps: number[] = [];
  const logs: string[] = [];

  return {
    calls,
    sleeps,
    logs,
    options: {
      cwd: "/pkg",
      label: "@konvert7/klint-linux-arm64",
      spawn(...args: unknown[]) {
        calls.push(args);

        return results[Math.min(calls.length, results.length) - 1];
      },
      sleep: async (ms: number) => {
        sleeps.push(ms);
      },
      logger: { log: (message: string) => logs.push(message) },
    },
  };
}

const TLOG = { status: 1, stderr: "npm error code TLOG_CREATE_ENTRY_ERROR\n" };
const OK = { status: 0, stdout: "+ @konvert7/klint-linux-arm64@1.15.1\n" };

describe("npmPublish", () => {
  test("publishes once with piped output when npm succeeds", async () => {
    const npm = npmReturning(OK);

    expect(await npmPublish(npm.options)).toEqual(OK);
    expect(npm.calls).toEqual([
      [
        "npm",
        ["publish", "--access", "public"],
        { cwd: "/pkg", encoding: "utf-8", stdio: ["ignore", "pipe", "pipe"] },
      ],
    ]);
    expect(npm.sleeps).toEqual([]);
  });

  test.each([
    { stderr: "npm error code TLOG_CREATE_ENTRY_ERROR" },
    { stdout: "npm error code ETIMEDOUT" },
    { stderr: "npm error code ECONNRESET" },
    { stderr: "npm error code EAI_AGAIN" },
    { stderr: "npm error code E503" },
  ])("retries a transient error and then succeeds: %p", async (output) => {
    const npm = npmReturning({ status: 1, ...output }, OK);

    expect((await npmPublish(npm.options)).status).toBe(0);
    expect(npm.calls).toHaveLength(2);
    expect(npm.sleeps).toEqual([RETRY_DELAY_MS]);
    expect(npm.logs).toEqual([
      "@konvert7/klint-linux-arm64: npm publish hit a transient error, retrying (attempt 2 of 3)",
    ]);
  });

  test("gives up after the last attempt with growing waits", async () => {
    const npm = npmReturning(TLOG);

    expect(await npmPublish(npm.options)).toEqual(TLOG);
    expect(PUBLISH_ATTEMPTS).toBe(3);
    expect(npm.calls).toHaveLength(3);
    expect(npm.sleeps).toEqual([30_000, 60_000]);
  });

  test.each([
    { status: 1, stderr: "npm error code E404\n" },
    { status: 1, stderr: "npm error code E403\n" },
    { status: 1 },
    { status: null },
  ])("does not retry an error npm would repeat: %p", async (result) => {
    const npm = npmReturning(result);

    expect(await npmPublish(npm.options)).toEqual(result);
    expect(npm.calls).toHaveLength(1);
    expect(npm.sleeps).toEqual([]);
  });

  test.each([
    "npm error You cannot publish over the previously published versions: 1.15.1.",
    "npm error cannot publish over previously published version 1.15.1",
  ])("a retry that finds the version published counts as success: %s", async (stderr) => {
    const npm = npmReturning(TLOG, { status: 1, stderr });

    expect((await npmPublish(npm.options)).status).toBe(0);
    expect(npm.logs.at(-1)).toBe(
      "@konvert7/klint-linux-arm64 was published by an earlier attempt"
    );
  });

  test("a version already published on the first attempt is still a failure", async () => {
    const taken = {
      status: 1,
      stderr:
        "npm error You cannot publish over the previously published versions: 1.15.0.",
    };
    const npm = npmReturning(taken);

    expect(await npmPublish(npm.options)).toEqual(taken);
    expect(npm.calls).toHaveLength(1);
  });

  test.each([
    OK,
    {
      status: 1,
      stderr: "npm error You cannot publish over the previously published versions",
    },
  ])("works without a logger on every retry path: %p", async (second) => {
    const npm = npmReturning(TLOG, second);
    const { logger: _logger, ...options } = npm.options;

    expect((await npmPublish(options)).status).toBe(0);
  });

  test("a success whose output mentions a network error is not retried", async () => {
    const npm = npmReturning({
      status: 0,
      stderr: "npm warn fetch ECONNRESET, retrying\n",
    });

    expect((await npmPublish(npm.options)).status).toBe(0);
    expect(npm.calls).toHaveLength(1);
  });

  test("echoes npm's output and stays quiet when there is none", async () => {
    const out = spyOn(process.stdout, "write").mockImplementation(() => true);
    const err = spyOn(process.stderr, "write").mockImplementation(() => true);

    try {
      await npmPublish(
        npmReturning({ status: 0, stdout: "out\n", stderr: "err\n" }).options
      );
      await npmPublish(npmReturning({ status: 0 }).options);

      expect(out.mock.calls).toEqual([["out\n"]]);
      expect(err.mock.calls).toEqual([["err\n"]]);
    } finally {
      out.mockRestore();
      err.mockRestore();
    }
  });
});

describe("isTransient", () => {
  test.each([
    ["npm error code E500", true],
    ["npm error code E599", true],
    ["npm error code E404", false],
    ["E500 without npm's prefix", false],
    ["npm error code TLOG_CREATE_ENTRY_ERROR", true],
    ["", false],
  ])("%s -> %p", (output, expected) => {
    expect(isTransient(output)).toBe(expected);
  });
});

test("wait resolves after the delay", async () => {
  const start = Date.now();

  await wait(20);

  expect(Date.now() - start).toBeGreaterThanOrEqual(15);
});
