import { spawnSync } from "node:child_process";
import { npmPublish } from "./npm-publish.js";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const NATIVE_PACKAGE_NAMES = [
  "@konvert7/klint-darwin-arm64",
  "@konvert7/klint-darwin-x64",
  "@konvert7/klint-linux-arm64",
  "@konvert7/klint-linux-x64",
  "@konvert7/klint-linux-x64-musl",
  "@konvert7/klint-win32-x64",
];

export async function verifyConditions(_, context) {
  const cwd = context.cwd ?? process.cwd();
  const packageJson = readPackageJson(cwd);

  if (!packageJson.name) {
    throw new Error("Root package.json must have a name before npm publish");
  }
}

export async function prepare(pluginConfig = {}, context) {
  const cwd = context.cwd ?? process.cwd();
  const version = context.nextRelease?.version;

  if (!version) {
    throw new Error("semantic-release did not provide nextRelease.version");
  }

  const packageJson = readPackageJson(cwd);
  packageJson.version = version;
  writePackageJson(cwd, packageJson);

  regenerateSchema(cwd, version, pluginConfig.spawnSync ?? spawnSync);
}

function regenerateSchema(cwd, version, spawn) {
  const args = ["run", "--quiet", "-p", "klint-rs", "--example", "generate_schema", "--", version];
  const result = spawn("cargo", args, {
    cwd,
    encoding: "utf-8",
    stdio: "inherit",
  });

  if (result.status !== 0) {
    throw new Error(`Schema generation failed with exit code ${result.status ?? -1}`);
  }
}

export async function publish(pluginConfig = {}, context) {
  const cwd = context.cwd ?? process.cwd();
  const spawn = pluginConfig.spawnSync ?? spawnSync;
  const version = context.nextRelease?.version;

  if (context.options?.dryRun) {
    context.logger?.log("Dry run: skipping npm publish");
    return;
  }

  if (!version) {
    throw new Error("semantic-release did not provide nextRelease.version");
  }

  const packageJson = readPackageJson(cwd);
  packageJson.optionalDependencies ??= {};
  for (const packageName of NATIVE_PACKAGE_NAMES) {
    packageJson.optionalDependencies[packageName] = version;
  }
  writePackageJson(cwd, packageJson);

  const result = await npmPublish({
    cwd,
    label: packageJson.name,
    spawn,
    sleep: pluginConfig.sleep,
    logger: context.logger,
  });

  if (result.status !== 0) {
    throw new Error(`npm publish failed with exit code ${result.status ?? -1}`);
  }
}

function readPackageJson(cwd) {
  return JSON.parse(readFileSync(join(cwd, "package.json"), "utf-8"));
}

function writePackageJson(cwd, packageJson) {
  writeFileSync(join(cwd, "package.json"), `${JSON.stringify(packageJson, null, 2)}\n`);
}
