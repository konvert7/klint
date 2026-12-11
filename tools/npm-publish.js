import { spawnSync } from "node:child_process";

// 2026-12-11: v1.15.0 stopped halfway on a Sigstore 500 (TLOG_CREATE_ENTRY_ERROR); retry errors the registry side causes
const TRANSIENT_ERRORS = [
  "TLOG_CREATE_ENTRY_ERROR",
  "ETIMEDOUT",
  "ECONNRESET",
  "EAI_AGAIN",
];
const SERVER_ERROR = /npm error code E5\d\d/;
const ALREADY_PUBLISHED = /cannot publish over (the )?previously published version/i;

/** @internal */
export const PUBLISH_ATTEMPTS = 3;
/** @internal */
export const RETRY_DELAY_MS = 30_000;

/**
 * Runs `npm publish` in `cwd`, echoing its output, and retries an error the
 * registry side caused. A retry that finds the version already there means an
 * earlier attempt went through. Returns the last spawn result.
 *
 * @param {{
 *   cwd: string,
 *   label: string,
 *   spawn?: (...args: any[]) => { status: number | null, stdout?: string, stderr?: string },
 *   sleep?: (ms: number) => Promise<unknown>,
 *   logger?: { log(message: string): unknown },
 * }} options
 */
export async function npmPublish({ cwd, label, spawn = spawnSync, sleep = wait, logger }) {
  for (let attempt = 1; ; attempt += 1) {
    const result = spawn("npm", ["publish", "--access", "public"], {
      cwd,
      encoding: "utf-8",
      stdio: ["ignore", "pipe", "pipe"],
    });
    echo(result);

    if (result.status === 0) return result;

    const output = [result.stdout, result.stderr].join("\n");

    if (attempt > 1 && ALREADY_PUBLISHED.test(output)) {
      logger?.log(`${label} was published by an earlier attempt`);
      return { ...result, status: 0 };
    }

    if (attempt === PUBLISH_ATTEMPTS || !isTransient(output)) return result;

    logger?.log(`${label}: npm publish hit a transient error, retrying (attempt ${attempt + 1} of ${PUBLISH_ATTEMPTS})`);
    await sleep(RETRY_DELAY_MS * attempt);
  }
}

/** @internal */
export function isTransient(output) {
  return TRANSIENT_ERRORS.some((code) => output.includes(code)) || SERVER_ERROR.test(output);
}

/** @internal */
export function wait(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function echo(result) {
  if (result.stdout) process.stdout.write(result.stdout);
  if (result.stderr) process.stderr.write(result.stderr);
}
