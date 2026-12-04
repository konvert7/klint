const commit = process.env.LINT_STAGE === "commit";

// 2026-12-04: one gate list for agent Stop hooks and pre-commit, as in PAL
const gates = [
  "check",
  "type-check",
  "knip",
  "jscpd",
  commit ? "klint" : "klint:hook",
  "madge",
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
