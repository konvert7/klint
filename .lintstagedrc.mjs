const commit = process.env.LINT_STAGE === "commit";
const githubActions = Boolean(process.env.GITHUB_ACTIONS);
// 2026-12-11: rumdl 0.4.1 ships no Windows ARM binary and Bun skips its x64 package there (npm view rumdl optionalDependencies)
const hasRumdl = !(process.platform === "win32" && process.arch === "arm64");

// 2026-12-04: one gate list for agent Stop hooks, pre-commit and CI, as in PAL
const gates = [
  githubActions ? "check --reporter=github" : "check",
  "type-check",
  "knip",
  "jscpd",
  commit ? (githubActions ? "klint:github" : "klint") : "klint:hook",
  "madge",
  // 2026-12-11: Markdown structure and style via rumdl, configured in .rumdl.toml (https://rumdl.dev)
  ...(hasRumdl ? ["md"] : []),
  "lf",
  commit ? "lock:check" : "lock:check --changed",
  "secretlint",
  "pack:check",
  "rust:fmt",
  "rust:check",
  "rust:clippy",
];

const run = (script) => () => `bun run ${script}`;

export default {
  "*": [gates.map(run)],
};
