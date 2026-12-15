<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/konvert7/klint/main/.github/assets/klint-wordmark-dark.svg" />
    <img src="https://raw.githubusercontent.com/konvert7/klint/main/.github/assets/klint-wordmark-light.svg" alt="klint" height="36" />
  </picture>
</h1>

[![CI](https://github.com/konvert7/klint/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/konvert7/klint/actions/workflows/ci.yml) [![npm version](https://img.shields.io/npm/v/@konvert7/klint)](https://www.npmjs.com/package/@konvert7/klint) [![npm downloads](https://img.shields.io/npm/dm/@konvert7/klint)](https://www.npmjs.com/package/@konvert7/klint) [![PyPI version](https://img.shields.io/pypi/v/klint)](https://pypi.org/project/klint/) [![crates.io version](https://img.shields.io/crates/v/klint-rs)](https://crates.io/crates/klint-rs) [![NuGet version](https://img.shields.io/nuget/v/Konvert7.Klint)](https://www.nuget.org/packages/Konvert7.Klint) [![License: MIT](https://img.shields.io/npm/l/@konvert7/klint)](https://www.npmjs.com/package/@konvert7/klint)

[Website](https://www.konvert7.com/klint) · [Docs](https://www.konvert7.com/klint/docs) · [Changelog](https://github.com/konvert7/klint/releases)

Architecture-as-Code linting for TypeScript, Python, Swift, Rust, C#, and C++ projects, in one native binary.

Biome, oxlint, Ruff, and SwiftLint are excellent at syntax, style, and fast local correctness. klint handles the rules that need project context: layer boundaries, singleton ownership, forbidden patterns, comment and file-size budgets, and repository policies that should block an AI agent or CI run before code lands.

Use klint when "please follow AGENTS.md" is not strong enough. Put the rule in `klint.yaml`, run `klint`, and make the constraint executable.

## Install

Published packages:

- npm: [@konvert7/klint](https://www.npmjs.com/package/@konvert7/klint)
- PyPI: [klint](https://pypi.org/project/klint/)
- crates.io: [klint-rs](https://crates.io/crates/klint-rs)
- NuGet: [Konvert7.Klint](https://www.nuget.org/packages/Konvert7.Klint)

For macOS native CLI usage:

```sh
brew tap konvert7/tap
brew install klint
```

With Cargo (installs the `klint-rs` binary):

```sh
cargo install klint-rs
```

For JavaScript and TypeScript projects (npm, pnpm, Yarn or Bun; Node.js 18+). The package runs the native binary for your platform, so no TypeScript or Bun runtime is involved:

```sh
npm install -D @konvert7/klint
```

Add a script:

```json
{
  "scripts": {
    "klint": "klint"
  }
}
```

Then create `klint.yaml` in your project root.

### Canary builds

Every push to the `canary` branch releases a prerelease such as `1.15.0-canary.1` on [GitHub Releases](https://github.com/konvert7/klint/releases) only, with the native archives for each platform attached. npm, PyPI, crates.io, NuGet, Homebrew and the VS Code extension keep the latest stable release. To try one, download the archive for your platform and put the `klint` binary on your `PATH`:

```sh
gh release download v1.15.0-canary.1 --repo konvert7/klint --pattern 'klint-*-linux-x64.tar.gz'
tar -xzf klint-1.15.0-canary.1-linux-x64.tar.gz
./klint-1.15.0-canary.1-linux-x64/klint --version
```

## Quickstart

```yaml
# klint.yaml
include: ["src"]

rules:
  core:
    no-async-predicate: error
    no-unguarded-json-parse: error
    no-sync-in-async:
      severity: error
      include: ["src/hooks/**"]

arch:
  layers:
    app: ["src/app/**"]
    data: ["src/data/**"]
    ui: ["src/components/**"]

  imports:
    - from: ui
      deny: data
      message: "UI components must go through app services, not data modules"
```

Run it:

```sh
npx klint
```

For machines and hooks:

```sh
npx klint --reporter=json
```

`--reporter=json` emits structured violations and exits `2` when errors are present. `--json` is a short alias for it. When a rule knows where the offending code starts, the violation also has `column` and `endColumn`; see [Text output](#text-output).

```json
{
  "violations": [
    {
      "rule": "arch/imports",
      "file": "src/components/Profile.tsx",
      "line": 3,
      "severity": "error",
      "message": "UI components must go through app services, not data modules",
      "fix": null
    }
  ],
  "summary": { "errors": 1, "warnings": 0 }
}
```

`klint --fix --reporter=json` prints the same shape for the violations left after fixing, with the number of fixes applied in `applied`:

```json
{ "applied": 2, "violations": [], "summary": { "errors": 0, "warnings": 0 } }
```

## What Klint Catches

klint is for rules that are too project-specific or context-heavy for a formatter.

| Problem | Example |
|---------|---------|
| Layer boundaries | `src/components/**` must not import from `src/data/**` |
| Singleton ownership | `process.env.API_KEY` may only appear in `src/lib/auth.ts` |
| Forbidden patterns | `console.log(` is blocked inside hook libraries |
| Raw JSX elements | `<button>` is blocked outside `src/components/ui/**` |
| File length | No file in `src/**` may exceed 300 lines |
| Syntax mistakes | An `async` callback passed to `.filter()` always passes |

Rules give agents room to move quickly because the unsafe moves are blocked structurally.

## CLI

```sh
klint [--config <dir>] [--fix[=safe]] [--reporter <name>] [--hook] [<path>...]
klint stats [--config <dir>]
klint migrate [--config <dir>] [--check]
klint install-skill [--agents <list>] [--symlink | --copy] [--force]
```

| Flag | Description |
|------|-------------|
| `--config <dir>` | Directory containing `klint.yaml` or `klint.config.json` (default: cwd) |
| `--fix` | Apply auto-fixes for fixable violations in-place. Works with the `text` and `json` reporters; `--reporter=github` is refused with exit 1 |
| `--fix=safe` | Apply only safe fixes, the ones that change layout and never behaviour (today: the blank-line rules). Code rewrites such as `no-string-match` and the `sonar/` fixes are unsafe and left for plain `--fix`. Skips the v1 config migration |
| `<path>...` | With `--fix`, fix only these files, or the files under these directories. The report still covers the whole project. A path that does not exist is skipped with a note |
| `--reporter <name>` | Output format: `text` (default), `json` for agents and scripts, `github` for pull request annotations. `--reporter=json` works too |
| `--hook` | Count this run as an agent hook run in `klint stats`, and keep the plain text format described below |
| `migrate` | Rewrite a v1 config to the v2 rule groups in place, keeping comments and blank lines |
| `migrate --check` | Exit 1 when the config is v1 and 0 when it is v2; never writes |

### Text output

With the default `text` reporter, klint writes a report to stderr in the style of Biome:

```text
klint: 1 error(s)

src/a.ts:1:11  [no-string-match] ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  × Use RegExp.exec() instead of String.match() for non-global regexes — use /x/.exec(s) instead.

  > 1 │ const m = s.match(/x/);
      │           ^^^^^^^^^^^^

klint: 1 violation(s) can be fixed automatically: run `klint --fix`.

klint: finished in 8ms
```

- On a terminal, errors are red, warnings yellow, and file paths and hints dimmed.
- When a rule knows where the offending code starts, the header ends in `line:column` and the source line is printed with the span underlined by carets. Rules that only know the line (arch/max-lines, the comment budgets and the config, skill and version advisories) print the header and message alone. Function-length and cognitive-complexity point at the function's name, the blank-line rules at the statement's keyword or the token that closes the block, arch/forbidden and arch/singleton at the match, and arch/imports at the import path (a branch of a multi-line Rust `use` list below the reported line stays line-only).
- Colour is off when `NO_COLOR` is set to a non-empty value or stderr is not a terminal (pipes, CI logs, redirected files). The column and carets stay.
- `--hook` keeps the text format of klint 1.7 byte for byte: no colour, no column, no carets.
- The JSON output carries the same position as `column` and `endColumn` (1-based, end exclusive, counted in UTF-16 code units the way editors count them). Violations from rules that only know the line have neither field.

### GitHub annotations

`--reporter=github` prints one [workflow command](https://docs.github.com/en/actions/reference/workflow-commands-for-github-actions) per violation, so GitHub Actions shows each one on the pull request diff:

```yaml
- run: npx klint --reporter=github
```

```text
::error file=src/components/Profile.tsx,line=3,title=arch/imports::UI components must go through app services, not data modules
```

Errors become `::error`, warnings `::warning`. The exit code is the same as with the other reporters.

`klint install-skill` installs the bundled rule-authoring skill for agent environments:

```sh
klint install-skill
```

The skill is embedded in the native engine, so this works from every distribution — the npm package, the PyPI wheel, the NuGet tool, and the standalone binary — not just Node projects.

Run on a terminal without `--agents`, `--symlink`, or `--copy`, it asks which agents to install for and how to store the skill. That is true of every distribution, since they all run the same native binary. Passing any of those flags, or piping stdin (CI, scripts, hooks), skips the questions and uses the defaults.

### Shared layout (default)

By default the skill lives in exactly one place and every other agent directory points at it:

```text
.agents/skills/klint-rules/         real skill + .klint-skill.json receipt
.claude/skills/klint-rules  ->      ../../.agents/skills/klint-rules
.cursor/skills/klint-rules  ->      ../../.agents/skills/klint-rules
```

`.agents/skills` is where opencode, Codex, and GitHub Copilot already read from, so it doubles as the hub. One source of truth means one file to diff, one receipt, and one warning when it drifts. The links are relative and stay inside the repo — nothing points into `node_modules`, so reinstalling dependencies can never break them.

Pass `--copy` instead to give every agent directory its own independent copy and receipt.

### Staleness and legacy links

Each installed skill carries a `.klint-skill.json` receipt recording the klint version and the SHA-256 of the skill it came from. Every later run compares that hash against the skill the installed klint ships:

```text
.agents/skills/klint-rules/SKILL.md:1  warn  klint/skill-stale
  this klint-rules skill was installed from klint 0.32.0 and no longer matches klint 0.33.0 — reinstall it with: klint install-skill
```

In the shared layout this fires once, not once per symlink. Hand-copied or edited skills have no receipt, so they are never flagged — and `install-skill` refuses to overwrite them unless you pass `--force`.

Earlier versions symlinked into `node_modules/@konvert7/klint`, which breaks the moment dependencies are reinstalled. klint now reports those:

```text
.claude/skills/klint-rules:1  warn  klint/skill-legacy-link
  this skill is a symlink into node_modules (../../node_modules/@konvert7/klint/skill/klint-rules), which breaks as soon as dependencies are reinstalled — run: klint install-skill
```

Running `klint install-skill` replaces those links with the shared layout, including links whose target is already gone. No `--force` needed — a symlink holds no content to lose.

### Stats

Every lint run is recorded in `.klint/stats.json` next to your config. `klint stats` prints the totals:

```text
klint stats (.klint/stats.json)

  runs                 42  (hook 30, direct 12)
  violations reported  61  (hook 48, direct 13)
  errors prevented     17  (caught by hook 11, direct 6)

  by rule                reported  prevented
    no-async-predicate         29          9
    arch/imports               20          5
    no-string-match            12          3
```

Violations reported counts every error and warning each run shows, so an unfixed error reported by three runs counts three times. That is the measure of how often klint stepped in. klint's own `klint/*` advisories, such as a stale skill, aren't counted.

Errors prevented is stricter: an error counts once, when a run reports it and a later run no longer does. Errors match by rule, file, and message, so moving code to another line doesn't count as a fix, and running klint again on an unfixed error doesn't count twice. Warnings aren't tracked as prevented. A prevented error is credited to the run that first caught it: pass `--hook` from agent hooks, and every other run (an agent's own shell, a person, CI) counts as direct.

`.klint/` contains a `.gitignore` with `*`, so git ignores the whole folder and nothing needs adding to your own `.gitignore`. Set `KLINT_NO_STATS=1` to stop recording. Stats are best effort: a read-only checkout never fails a lint run.

## Upgrading from klint 0.x

klint 1.0 runs one native engine on every platform. The TypeScript engine is gone, and with it:

- **`--engine`, `--rules` and `--debug`.** Remove them from scripts and hooks.
- **Custom rules in `klint.rules.ts`.** The file is ignored, and klint warns with `klint/unsupported-rule` so you notice. Express the policy as an `arch` rule (`forbidden`, `singleton`, `imports`) where you can.
- **The rules that needed TypeScript's type checker.** They are ignored with a `klint/unsupported-rule` warning that names the replacement, when one exists. Turn them off in `klint.yaml` to silence it.

| Removed rule | Replacement |
|--------------|-------------|
| `no-floating-promise` | Biome `nursery/noFloatingPromises` |
| `no-misused-promises` | Biome `nursery/noMisusedPromises` |
| `no-object-in-template` | Biome `nursery/noBaseToString` |
| `no-date-equality` | none yet |
| `no-optional-chain-on-non-nullable` | none yet |

The npm package needs Node.js 18+ and no longer installs `typescript`, `zod`, `yaml` or `@clack/prompts`.

## Configuration

`klint.yaml` lives at your project root alongside tools like `biome.json`, `tsconfig.json`, and `knip.json`.

```yaml
# yaml-language-server: $schema=./klint.schema.yaml

include: ["src"]

rules:
  recommended: true
  core:
    no-unguarded-json-parse: error
    no-async-predicate: error
    no-sync-in-async:
      severity: error
      include: ["src/server/**"]
  sonar:
    prefer-string-replaceall: warn

arch:
  layers:
    server: ["src/server/**"]
    client: ["src/client/**"]

  imports:
    - from: client
      deny: server
      message: "Client code must not import server-only modules"
```

`include` selects source files to lint. Patterns support `**` globs and `!` negation.

Inside a git repository, klint skips every file git ignores: `.gitignore` files at every level (including ones above the config, up to the repository root) and `.git/info/exclude`. `node_modules`, `dist` and build output therefore need no `!` patterns, provided they are in `.gitignore`. An ignored file stays skipped even when an `include` pattern names it. Outside a git repository, `.gitignore` files are not read, and klint lints whatever `include` selects. Set `respectGitignore: false` to lint ignored files too. Your global git excludes file (`core.excludesFile`) is not read, so a run gives the same result on every machine.

A rule whose scope contradicts these settings can never fire, so klint warns with `klint/contradiction` at the glob's line in `klint.yaml`: an `in:` glob (or a layer it names) whose folder exists but is git-ignored, excluded by a `!` pattern in `include`, or outside every `include` pattern, and an `arch.paths` glob whose folder is git-ignored or excluded. A glob that matches nothing is not a contradiction: a forbidden path that is absent is the passing state. A glob that starts with a wildcard (`**/*.orig`) is never checked.

`rules` has three parts. Each rule is `"error"`, `"warn"`, `"off"`, or an options object with `severity` and/or `include`.

- `recommended: true` enables the six sonar rules at `error`.
- `core` holds the built-in rules, by name.
- `sonar` holds the sonar rules, by name without the `sonar/` prefix. An entry here overrides `recommended`.

The rule ids in the output stay `sonar/…`, for example `sonar/prefer-at`.

**v1 still works.** The flat map under `rules` (with `sonar/` prefixes) and `plugins: [sonar]` are still read. A v1 config gets one `klint/config` warning. `klint migrate` or `klint --fix` upgrades it in place and keeps comments, blank lines and key order. It refuses, naming the line, when it cannot do that safely: YAML anchors, aliases, tags, a flow-map `rules`, duplicate keys, or a config that mixes v1 and v2 keys. A mixed config is read as v2 and the v1 entries are ignored, with one warning. `no-date-equality` and `no-floating-promise` move to `rules.experimental`. A v1 config ignores them, so after the migration they run for the first time; `klint migrate` prints how many findings each one has.

`arch` declares architecture constraints without writing a custom rule.

The [klint docs](https://www.konvert7.com/klint/docs) have the full configuration and rule reference.

`klint.config.json` is still supported for backwards compatibility.

### Editor support

The package ships `klint.schema.json` and `klint.schema.yaml`, so the recommended
setup points at the installed copy:

```yaml
$schema: ./node_modules/@konvert7/klint/klint.schema.json
```

That file is installed alongside klint itself, so it cannot drift — upgrading klint
upgrades the schema with it. Both the inline `$schema` key above and the
`# yaml-language-server: $schema=…` modeline work; when both are present the modeline
wins. `klint.config.json` files are handled by the editor's built-in JSON support.

### Pinning the schema version

To pin a specific published schema instead, set `$schema` to a version-tagged URL:

```yaml
$schema: https://raw.githubusercontent.com/konvert7/klint/refs/tags/v0.29.0/klint.schema.json
```

When the tagged version differs from the installed klint, the run reports a
`klint/schema-version` warning naming both versions and the URL to move to. It is a
warning, not an error — the exit code is unaffected. Local paths carry no version and
are never checked, which is why the installed copy above never warns.

This check runs when klint runs. Editors validate the config's *shape* against the
schema, but have no way to compare it against the installed klint, so the warning
appears in klint's output rather than as an editor diagnostic.

`klint --version` prints the installed version.

## Architecture as Code

The `arch:` section turns project boundaries into executable policy.

### Layers

Define named file groups once, then reference them from import rules:

```yaml
arch:
  layers:
    core: ["src/core/**", "src/lib/**"]
    features: ["src/features/**"]
    adapters: ["src/adapters/**"]
```

### Import Boundaries

Use `deny` to block one layer from importing another:

```yaml
arch:
  imports:
    - from: features
      deny: adapters
      message: "Features must use core ports, not adapter implementations"
      severity: error
```

Use `allow` for whitelist mode. Anything not listed is denied:

```yaml
arch:
  imports:
    - from: ["src/data/**"]
      allow: ["src/data/**", "src/db/**", "src/types/**"]
      message: "Data modules may only depend on data, db, and types"
```

Every rule reads the module specifier off the AST, so `import`, dynamic
`import()`, and re-exports all count as dependencies — `export { x } from "…"`
and `export * from "…"` cross a boundary exactly like an import does.

Allow type-only imports when runtime imports are forbidden:

```yaml
arch:
  imports:
    - from: core
      deny: adapters
      type-only: allow
      message: "Core may reference adapter types, but not adapter values"
```

This covers `import type`, `export type … from`, and — in Python — every import
inside an `if TYPE_CHECKING:` block. The `else` and `elif` branches of such a
guard stay runtime imports and are still reported.

Block npm packages and `node:` builtins with `deny-packages`. `deny` and `allow` work on layers of
project files, so they can never reach a specifier that doesn't resolve to one — that is what
`deny-packages` is for:

```yaml
arch:
  imports:
    - from: ["src/dao/**"]
      deny-packages: ["next/headers", "node:fs"]
      message: "Data access must not read request state or touch the filesystem"
```

Matching is per segment, so `next` also covers `next/headers` while leaving `nextra` alone,
and `next/headers` does not match `next/navigation`. Python splits on dots instead, so the same
rule blocks pip packages and stdlib modules — `os` covers `os.path` and leaves `oscrypto` alone:

```yaml
arch:
  imports:
    - from: ["src/app/jobs/**"]
      deny-packages: ["requests", "os"]
      message: "Jobs must go through the http client and config"
```

Swift splits on dots as well and matches at module granularity, which makes system frameworks —
exactly the imports that never resolve to a project file — the natural target:

```yaml
arch:
  imports:
    - from: ["Sources/App/Core/**"]
      deny-packages: ["UIKit", "Foundation"]
      message: "Core must stay free of UI and platform frameworks"
```

The specifier comes off the AST rather than a
text scan, so static imports and dynamic `import()` are both caught while a mention inside a comment
or string is not. `type-only: allow` exempts `import type` here too. `deny-packages` composes with
`deny` in the same rule — one covers packages, the other project paths.

### Forbidden Patterns

Block literal string patterns inside a scoped layer:

```yaml
arch:
  forbidden:
    - pattern: "console.log("
      in: ["src/hooks/**"]
      message: "Hook output must go through the structured output API"

    - pattern: "process.exit("
      in: ["src/lib/**"]
      message: "Libraries should return or throw, not terminate the process"
```

Match a **regular expression** instead of a literal by prefixing the pattern with `re:` — useful for value-shaped policies such as off-system utility classes. Regexes use the RE2 subset (no lookaround or backreferences):

```yaml
arch:
  forbidden:
    - pattern: 're:\b(?:p|gap)-\[' # reject Tailwind arbitrary values like p-[18px]
      in: ["src/**/*.tsx"]
      message: "Use the spacing scale, not arbitrary bracket values"
```

A literal pattern that itself begins with `re:` cannot be expressed — such a value is always read as a regex.

Block raw JSX/HTML elements with `jsx-element` to push consumers onto design-system primitives. It is AST-matched on intrinsic (lowercase) tag names, so it is robust to whitespace, attributes, and lookalikes like `<buttonGroup>`:

```yaml
arch:
  forbidden:
    - jsx-element: ["button", "input", "label"]
      in: ["src/app/**/*.tsx", "src/components/**/*.tsx", "!src/components/ui/**"]
      message: "Use the design-system primitives in @/components/ui/* instead of raw HTML elements"
```

`jsx-element` matches intrinsic HTML elements only — not custom components like `<Button>`. Use `arch.imports` to restrict those.

### Required and Forbidden Paths

Require that a file or folder exists, or forbid one, by looking at the file tree instead of file contents:

```yaml
arch:
  paths:
    - required: "src/lib/auth.ts"
      message: "Auth lives in one place"
    - forbidden: ["src/legacy/**", "**/*.orig", "!fixtures/**"]
      message: "Delete it instead of keeping it around"
```

- `required` globs must each match at least one existing file or folder; an empty folder counts. A missing one is reported at its line in `klint.yaml`.
- `forbidden` globs must match nothing. Each match is reported once, at line 1 of the path: a forbidden folder is reported, not every file inside it. Any file type counts, not only the ones klint lints. An entry starting with `!` excludes the paths it matches.
- Paths git ignores (with `respectGitignore` on, the default) and paths `include` excludes with `!` do not count, so `forbidden: "dist/**"` is silent when `dist/` is in `.gitignore`. `.git` never counts. The positive `include` patterns do not narrow path rules: they choose which files are linted, and a path rule looks at the whole project.

### Singleton Locations

Enforce that a pattern appears only in one designated file:

```yaml
arch:
  singleton:
    - pattern: "process.env.API_KEY"
      only: "src/lib/auth.ts"
      in: ["src/**"]
      message: "Use the auth module"
```

Like `forbidden`, a singleton `pattern` may use the `re:` regex prefix for value-shaped matches.

`singleton` accepts `jsx-element` too — pin a raw element to the one primitive file that is allowed to render it:

```yaml
arch:
  singleton:
    - jsx-element: "button"
      only: "src/components/ui/button.tsx"
      in: ["src/**/*.tsx"]
      message: "Raw <button> belongs only to the Button primitive"
```

### Max File Length

Cap how long any file in a layer may grow. The limit counts every physical line — blanks and comments included — and a file over it is flagged at the first line past the limit:

```yaml
arch:
  maxLines:
    - limit: 300
      in: ["src/**"]
      message: "Split this module"   # optional — defaults to a message naming the limit

    - limit: 600                      # different ceilings per scope
      in: ["tests/**"]
```

`maxLines` applies to every language klint scans, with no formatter dependency.

### Markdown Section Length

Keep the sections of a Markdown file within a size window, so an `AGENTS.md` section stays short without going empty. A section is a heading and everything up to the next heading of the same or a higher level, subsections included. Its size runs from the heading line to its last non-blank line, and HTML comments (`<!-- … -->`, such as a template's guidance) do not count, so an unfilled template section stays below a minimum:

```yaml
arch:
  sectionLength:
    - level: 2                      # optional — omitted, every heading level is checked
      lines: {min: 3, max: 40}      # inclusive; either bound is optional
      chars: {max: 2500}            # characters, not bytes
      in: ["**/AGENTS.md"]
      message: "Keep AGENTS.md sections short"   # optional — defaults to one naming the section, its size and the bound
```

A section outside the window is reported at its heading. Headings inside code fences, block quotes and list items do not start a section, and neither do frontmatter or the text before the first heading. Heading levels, lists and spacing are a Markdown linter's job, such as [rumdl](https://rumdl.dev), not klint's.

### Config and Other Text Files

`forbidden`, `singleton` and `maxLines` also check files that are not source code, such as `package.json`, YAML, TOML, `.prisma` schemas, `.env.example` or a `Dockerfile`, when an `in:` glob names them:

```yaml
include: ["."]
arch:
  forbidden:
    - pattern: "\"^"
      in: "**/package.json"
      message: "Pin exact versions"
  maxLines:
    - limit: 400
      in: "prisma/*.prisma"
```

- A glob names files when its last part has a literal in it (`**/package.json`, `*.yaml`, `prisma/*.prisma`), or when it is the path of an existing file. `**` and `src/**` keep meaning the source files, so an existing rule never starts reading READMEs or lockfiles.
- `include` and `.gitignore` still apply: with `include: ["src"]`, a `package.json` at the root is not read.
- These files are read as plain text, line by line. `jsx-element`, `arch.imports`, the comment budgets and the source rules never run on them.
- A file a glob names must be UTF-8 text; a binary file stops the run with a read error.

### Config Keys

For JSON (comments allowed), YAML and TOML files, `forbidden` and `required` can check a key and its value instead of a line:

```yaml
arch:
  forbidden:
    - key: "dependencies.*"
      pattern: "re:^[\\^~]"
      in: "**/package.json"
      message: "Pin exact versions"
    - key: "services.*.image"
      pattern: "re::latest$"
      in: "compose.yaml"
      message: "Pin image tags"
  required:
    - key: compilerOptions.strict
      pattern: "true"
      in: tsconfig.json
      message: "Keep strict mode on"
    - key: package.rust-version
      in: Cargo.toml
      message: "Set rust-version"
```

- `key` is a dotted path, or a list of them. Within a segment `*` matches any text (`*Dependencies`), `**` matches one or more segments (`overrides.**`), and list items are numbered from 0 (`jobs.*.steps.0.uses`). In a list, an entry starting with `!` excludes the keys it matches. A key name that itself contains a dot cannot be written. TOML tables, dotted keys and `[[array]]` tables give the same paths as the nested form.

- `pattern` is the value to match. A literal must equal the value's text exactly (`true`, `2024`); `re:` searches with a regular expression. Quotes around strings are not part of the value.

- `forbidden` with `key` reports each key whose value matches `pattern`. Without `pattern`, it reports the key itself.

- `required` without a wildcard reports a missing key on line 1 of the file, and the key if its value does not match `pattern`. A parent counts as present when it has children, so `dependencies` is found through `[dependencies.serde]`.

- A selector picks list entries by a sibling value instead of their position: `env[name=DB_ENDPOINT].value_from` is the `value_from` of every `env` entry whose `name` is exactly `DB_ENDPOINT`, wherever it sits in the list. With `required` and no wildcard, a file with no such entry, or an entry without the key, is reported on line 1, and a wrong value at its key. A dot inside the brackets belongs to the value (`hosts[name=db.internal].port`).

- `required` with a wildcard means "every match": each matching key that has a value must match `pattern`, and a file with no match is fine. This pins every dependency in every `package.json` to an exact version, except packages stamped at release:

  ```yaml
  required:
    - key: ["*Dependencies.*", "overrides.**", "!optionalDependencies.@acme/native-*"]
      pattern: "re:^\\d+\\.\\d+\\.\\d+(-[0-9A-Za-z.-]+)?(\\+[0-9A-Za-z.-]+)?$"
      in: "**/package.json"
      message: "Pin exact versions"
  ```

- The report points at the key's line and column. A file that does not parse is skipped.

- In a Markdown file, the keys are those of its YAML frontmatter: the block between a `---` first line and the next `---` (or `...`) line. A file without frontmatter has no keys, so `required` reports each key missing on line 1:

  ```yaml
  required:
    - {key: name, in: "skills/**/SKILL.md", message: "Name the skill"}
    - {key: status, pattern: "re:^(draft|published)$", in: "docs/adr/*.md", message: "Set the ADR status"}
  ```

- `required` with only `pattern` (no `key`) requires text: every file in scope must have a line that matches, in any text file the `in:` glob names. A file without one is reported on line 1. This requires a section in every `AGENTS.md`:

  ```yaml
  required:
    - {pattern: "re:^## Testing$", in: "**/AGENTS.md", message: "Say how to test"}
  ```

  The match is per line. In a Markdown file, lines inside fenced or indented code blocks do not count, so a `## Testing` in an example does not satisfy the rule. `forbidden` still matches inside code blocks, where banned commands usually are.

- The file type comes from the extension: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, and `.md`/`.markdown` for frontmatter. The `in:` glob must name the files, as for any config file (see above).

### Comment Budgets

Push intent into names and code rather than prose — and keep token cost down — by capping how much of a file may be comments. Two independent limits, both counting only ordinary `//`, `/* */`, and `#` comments; doc-comments (`/** */` JSDoc and Python docstrings) are exempt by default so documentation stays free.

`maxCommentDensity` caps the share of a file's physical lines that are comment lines. The denominator is total physical lines (the same count `maxLines` uses), so blank lines dilute the ratio:

```yaml
arch:
  maxCommentDensity:
    - limit: 5                # percent — no more than 5% of the file may be comments
      in: ["src/**"]
      message: "Encode intent in names, not comments"   # optional
```

`maxCommentBlock` caps how many consecutive comment lines may stack into one block, flagged at the first line past the limit. A tall explanation should become a well-named function instead:

```yaml
arch:
  maxCommentBlock:
    - limit: 2                # at most 2 comment lines in a row
      in: ["src/**"]
```

Set `countDocComments: true` on either rule to count doc-comments toward the limit as well.

Some comments are machinery rather than prose — markers a build or codegen step reads, region pragmas — and counting them makes both limits measure the wrong thing. `ignore` exempts them, on either rule:

```yaml
arch:
  maxCommentDensity:
    - limit: 5
      in: ["src/**"]
      ignore: ["@codegen:"]     # literal substring, or "re:" for a regex
```

An ignored line still counts in the density denominator — it is a physical line like code — and still holds a comment block together, so a marker cannot be sprinkled between comment lines to split an over-tall block. Matching tests the physical source line and therefore only ever applies to lines already lexed as comments.

### Language Support

klint scans TypeScript/JavaScript (`.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs`), Python, Swift, Rust, C#, and C++ (`.cpp`, `.cc`, `.cxx`, `.c++`, `.hpp`, `.hh`, `.hxx`, `.h++`, `.h`). Every architecture rule is enforced from the same `klint.yaml`, but what a rule can *see* depends on what the language actually has.

| | TypeScript / JavaScript | Python | Swift | Rust | C# | C++ |
|---|---|---|---|---|---|---|
| **Parser** | tree-sitter | tree-sitter | tree-sitter | tree-sitter | tree-sitter | tree-sitter |
| `arch.imports` — static | ✅ | ✅ | ✅ | ✅ `use` | ✅ `using` | ✅ `#include` |
| `arch.imports` — dynamic | ✅ `import()` | ✅ `importlib.import_module`, `__import__` | — | — | — | — |
| `arch.imports` — re-exports | ✅ `export … from` | — | ✅ `@_exported import` | ✅ `pub use` | — | — |
| `arch.imports` — multi-target | — | ✅ `import a, b` | — | ✅ `use a::{b, c}` | — | — |
| `type-only: allow` | ✅ `import type` | ✅ `if TYPE_CHECKING:` | — | — | — | — |
| Path aliases | ✅ `tsconfig.json` `paths` | — | — | — | — | ✅ `arch.includeDirs`, the `-I` order |
| Module resolution | relative paths + alias chains | relative, absolute, and PEP 420 namespace packages | module name against project dirs and file stems | `crate::`/`self::`/`super::` against the directory tree | `using` namespace against project namespace declarations | quoted `#include` next to the including file, then `arch.includeDirs`; `<system>` only `arch.includeDirs` |
| `deny-packages` | ✅ `/` segments | ✅ `.` segments | ✅ `.` segments, module granularity | ✅ `::` segments | ✅ `.` segments | ✅ `/` segments of the include path |
| `arch.forbidden` / `singleton` — `pattern` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `arch.forbidden` / `singleton` — `jsx-element` | ✅ | — | — | — | — | — |
| `arch.maxLines` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `arch.maxCommentDensity` / `maxCommentBlock` | ✅ `//`, `/* */`, `/** */` docs | ✅ `#` | ✅ `//`, `/* */`, `///` and `/** */` docs | ✅ `//`, `/* */`, `///` and `//!` docs | ✅ `//`, `/* */`, `///` and `/** */` docs | ✅ `//`, `/* */`, Doxygen `///`, `//!`, `/** */` and `/*! */` docs |
| Built-in rules and plugins | ✅ | ✗ ¹ | ✗ ¹ | ✗ ¹ | ✗ ¹ | ✗ ¹ |

**✅** supported · **—** the language has no equivalent construct · **✗** not supported yet

¹ except `blank-line-before-control-flow` and `blank-line-after-block`, which run on all six languages.

A dash is not a gap. Swift has no dynamic import expression, no `import type`, and one module per declaration; Rust has no dynamic import and no type-only import; C# has no dynamic `using`, no type-only import, and one namespace per `using`; C++ has no dynamic include, no re-export and no type-only include. Those rows can never be filled. The `✗` rows are real limits: the rule set and custom rules are written against the TypeScript AST, and type-aware rules need a type checker that only the TS engine has. The one exception is the pair of blank-line rules, which read each language's own syntax tree and so run on all six.

Imports are read off the AST in every language, so a specifier written inside a comment or a string is never an import — including nested Swift block comments.

### Python Architecture Checks

klint applies architecture rules to Python projects:

```yaml
include: ["src"]

rules: {}

arch:
  layers:
    jobs: ["src/app/jobs/**"]
    lib: ["src/app/lib/**"]
    config: ["src/app/config.py"]

  imports:
    - from: jobs
      deny: lib
      message: "Jobs must use service APIs, not import lib directly"

  forbidden:
    - pattern: "print("
      in: jobs
      message: "Use the logger"

  singleton:
    - pattern: "os.environ[\"API_KEY\"]"
      only: "src/app/config.py"
      in: ["src/**"]
      message: "Use app config"
```

Python import checks support relative imports such as
`from ..lib.auth import load_key` and project-resolvable absolute imports such
as `from app.lib.auth import load_key`. Every target of a multi-target statement
is checked, so `import json, app.lib.auth` and `from . import helper, sibling`
report per target rather than only the first one. Dynamic imports count too:
`importlib.import_module("app.lib.auth")` and `__import__("app.lib.auth")` are
read off the AST, including a renamed `from importlib import import_module as
load`. A same-named call that is not bound to `importlib` — `self.import_module(…)` —
is not an import and is left alone. A package import resolves through
`<module>.py`, `<module>/__init__.py`, or a `<module>/` directory holding
scanned `.py` files, so PEP 420 namespace packages with no `__init__.py` are
covered. External packages that do not resolve to project files, such as
`requests`, are ignored by `deny`/`allow` and are the target of `deny-packages`
instead. This is architecture enforcement, not full packaging or
virtual-environment analysis.

### Swift Architecture Checks

klint applies architecture rules to Swift projects:

```yaml
include: ["Sources"]

rules: {}

arch:
  layers:
    ui: ["Sources/App/UI/**"]
    core: ["Sources/App/Core/**"]
    config: ["Sources/App/Config/**"]

  imports:
    - from: ui
      deny: core
      message: "UI must use app services, not import Core directly"

  forbidden:
    - pattern: "URLSession.shared"
      in: ui
      message: "Use the networking client"

  singleton:
    - pattern: "ProcessInfo.processInfo.environment[\"API_KEY\"]"
      only: "Sources/App/Config/AppConfig.swift"
      in: ["Sources/**"]
      message: "Use AppConfig"
```

Swift import checks read declarations off the AST, covering `import Core`,
`@_exported import Core`, `@testable import Core`, `import struct Models.User`,
and submodule paths such as `import Core.Session`. Because the specifier comes
from the parse tree, an `import` written inside a `//` or `/* */` comment is not
an import — including nested block comments. Imported modules resolve against
discovered project Swift directories and file stems. System or package modules
that are not present in the project, such as `Foundation`, are ignored. This is
architecture enforcement, not full SwiftPM or Xcode build graph analysis.

Comment budget rules apply to Swift too, where `///` counts as a doc-comment
alongside `/** */`.

### Rust Architecture Checks

klint applies architecture rules to Rust crates:

```yaml
include: ["crates/**/*.rs", "!target/**"]

rules: {}

arch:
  layers:
    cli: ["crates/app/src/cli/**"]
    domain: ["crates/app/src/domain/**"]
    storage: ["crates/app/src/storage/**"]

  imports:
    - from: domain
      deny: storage
      message: "Domain logic must not reach into the storage layer"
    - from: domain
      deny-packages: ["reqwest", "tokio"]
      message: "Keep I/O crates out of the domain layer"

  maxLines:
    - limit: 500
      in: [cli, domain, storage]
```

Rust import checks read `use` declarations off the AST, and every target of a
braced list becomes its own record — `use a::{b::{c, d}, e as f}` is checked as
`a::b::c`, `a::b::d`, and `a::e`. Aliases contribute their path, `*` wildcards
contribute the path they glob, and a bare `self` in a list names its own prefix.
`pub use` re-exports are checked the same way as plain `use`.

Paths starting with `crate::`, `self::`, or `super::` resolve against the
directory tree by convention: klint walks down from the crate's `src` directory
(the one holding `lib.rs` or `main.rs`), probing `foo.rs` then `foo/mod.rs` at
each step and keeping the longest prefix that lands on a real file. Everything
after that prefix is treated as an item inside the module. A path with no
module file, such as `crate::handle` for a function in the crate root or an
inline `mod x { }`, lands on the crate root: `lib.rs`, or `main.rs` for a binary
crate. A file's paths to its own items are not imports. External crates have
no file to resolve to and are ignored by `deny`/`allow`, which is what
`deny-packages` is for — it matches on `::` segments, so `tokio` denies
`tokio::sync::Mutex` but never `tokio_util`. This is architecture enforcement,
not a Cargo build graph or `#[path]` attribute resolver.

Comment budget rules apply to Rust too, where both `///` and `//!` count as
doc-comments.

### C# Architecture Checks

klint applies architecture rules to C# projects:

```yaml
include: ["src"]

rules: {}

arch:
  layers:
    web: ["src/Web/**"]
    data: ["src/Data/**"]
    config: ["src/Config/**"]

  imports:
    - from: web
      deny: data
      message: "Web must use app services, not import the data layer directly"
    - from: web
      deny-packages: ["Newtonsoft"]
      message: "Use System.Text.Json instead of Newtonsoft"

  forbidden:
    - pattern: "Console.WriteLine("
      in: web
      message: "Use the logger"
```

C# import checks read `using` declarations off the AST, covering `using System;`,
qualified namespaces such as `using System.Collections.Generic;`, `using static
System.Math;`, `global using System.Linq;`, and aliases such as `using Json =
Newtonsoft.Json;` — an alias resolves to its target namespace, not the alias
name. Because the specifier comes from the parse tree, a `using` written inside a
`//` or `/* */` comment is not an import.

C# namespaces are decoupled from disk layout, so klint indexes the `namespace`
declarations across the project — block and file-scoped alike — and resolves a
`using` against that index. Namespaces that no project file declares, such as
`System`, are ignored by `deny`/`allow` and are the target of `deny-packages`
instead, which matches on `.` segments so `Newtonsoft` denies `Newtonsoft.Json`
but never `NewtonsoftShim`. This is architecture enforcement, not a full MSBuild
or NuGet restore graph.

Comment budget rules apply to C# too, where `///` XML doc comments count as
doc-comments alongside `/** */`.

### C++ Architecture Checks

klint applies architecture rules to C++ sources and headers:

```yaml
include: ["src"]

rules: {}

arch:
  includeDirs: ["include", "third_party"]   # the compiler's -I flags, in order

  layers:
    ui: ["src/ui/**", "include/ui/**"]
    data: ["src/data/**", "include/data/**"]

  imports:
    - from: ui
      deny: data
      message: "UI must go through services, not include data headers"
    - from: ["src/**"]
      deny-packages: ["boost"]
      message: "Use the standard library instead of Boost"

  forbidden:
    - pattern: "printf("
      in: ui
      message: "Use the logger"
```

`#include` is C++'s import. klint reads it off the AST wherever it sits, including
inside `#if` branches and namespaces, so an include in a comment or a string is
never an import. An include whose path is a macro names no file and is skipped.

Includes resolve the way the compiler finds them. A quoted include tries the
including file's own directory, then each directory in `includeDirs`; a
`<system>` include tries only `includeDirs`. The first directory that holds the
header wins, and `deny`/`allow` check that file. A header found in none of them,
such as `<vector>`, stays unresolved rather than guessed. List the directories
your build passes with `-I`, in the same order; klint does not read
`compile_commands.json` or CMake.

`deny-packages` matches the include path in either form on `/` segments, whether
or not it resolves: `boost` denies `<boost/asio.hpp>` even when `third_party`
holds a vendored copy, and `"boost/json.hpp"`, but never `<boostrap.h>`.

Comment budgets count `//` and `/* */`; Doxygen's `///`, `//!`, `/** */` and
`/*! */` are doc-comments. `.h` files are read as C++; `.c` files are not
scanned.

tree-sitter parses C++ without running the preprocessor. Code that only makes
sense after macro expansion can parse with errors; the blank-line rules and
`function-length` skip a file with a syntax error rather than report on a guess.
The blank-line rules also leave statements inside `#if`/`#ifdef` branches
unchecked, and a preprocessor line such as `#pragma omp parallel for` directly
above a statement separates it like a blank line.

## Built-in Rules

| Rule | Description |
|------|-------------|
| `no-unguarded-json-parse` | `JSON.parse()` called outside a `try` block; one in `catch` or `finally` counts as unguarded |
| `no-sync-in-async` | Sync filesystem calls inside async functions |
| `no-async-predicate` | Inline `async` function passed to `filter`, `some`, `every`, `find` or `findIndex`; without types, any receiver counts |
| `no-nested-template-literals` | Template literals nested inside template literals |
| `no-consecutive-array-push` | Multiple consecutive `push()` calls that should be grouped |
| `no-string-match` | `String#match()` usage better expressed with clearer APIs |
| `blank-line-before-control-flow` | Blank line above a control-flow statement that follows another statement; autofix |
| `blank-line-after-block` | Blank line below a block statement when another statement follows; autofix |
| `cognitive-complexity` | Function whose cognitive complexity (SonarJS / SonarSource model) is above its `warn`/`error` limits, in TypeScript/JavaScript, Python, Swift, Rust, C# and C++; opt-in, no autofix |
| `function-length` | Function whose body has more lines than its `warn`/`error` limits (counted like Biome's `noExcessiveLinesPerFunction`), in all six languages; opt-in, no autofix |
| `naming-convention` | Function and class names that break their language's convention (TS/JS like Biome's `useNamingConvention`); opt-in, unsafe rename fix for local TS/JS names |

Rules that needed TypeScript's type checker were removed in 1.0; see [Upgrading from klint 0.x](#upgrading-from-klint-0x).

### Blank lines around control flow

`blank-line-before-control-flow` asks for a blank line above a control-flow statement that follows another statement in its block. `blank-line-after-block` asks for a blank line below a block statement when another statement follows it in the same block. Both work on TypeScript/JavaScript, Python, Swift, Rust, C# and C++. They are opt-in, and `klint --fix` inserts the missing line.

```yaml
rules:
  core:
    blank-line-before-control-flow: error
    blank-line-after-block: warn
```

```yaml
rules:
  core:
    blank-line-before-control-flow:
      severity: error
      include: ["src/**", "!src/generated/**"]
      statements: [if, for, while, switch, try, return, guard, loop, with]
      allowSetup: true
      guards: true
    blank-line-after-block:
      severity: warn
      include: ["src/**"]
      statements: [if, for, while, switch, try, guard, loop, with]
      guards: true
```

- `statements` lists the statement kinds a rule targets. The default is every kind the rule supports. `statements: []` turns the rule off. `match` is an alias of `switch`. `return` is valid only for `blank-line-before-control-flow`. An unknown keyword, or `return` on the after rule, produces one `klint/config` warning, and the remaining keywords still apply.
- `allowSetup` (before rule only, default `true`) turns the setup exception on or off, described below.
- `guards` (both rules, default `false`) groups braceless guards, described below.

| keyword | TypeScript / JavaScript | Python | Swift | Rust | C# | C++ |
|---|---|---|---|---|---|---|
| `if` | `if` | `if` | `if` | `if`, `if let` | `if` | `if` |
| `for` | `for`, `for…in`, `for…of` | `for` | `for…in` | `for` | `for`, `foreach` | `for`, range `for` |
| `while` | `while`, `do…while` | `while` | `while`, `repeat…while` | `while`, `while let` | `while`, `do…while` | `while`, `do…while` |
| `switch` (alias `match`) | `switch` | `match` | `switch` | `match` | `switch` statement | `switch` |
| `try` | `try` | `try` | `do` | — | `try` | `try` |
| `return` (before rule only) | `return` | `return` | `return` | `return` | `return` | `return` |
| `guard` | — | — | `guard` | — | — | — |
| `loop` | — | — | — | `loop` | — | — |
| `with` | — | `with` | — | — | — | — |

**Comments.** A comment that starts its own line directly above a statement belongs to that statement. The before rule puts the blank line above the comment. The after rule puts the blank line between the block and a comment that follows the block, so the comment stays with the statement below.

**Setup exception.** With `allowSetup: true`, the before rule skips an `if`, `guard` or `switch` whose condition uses a name assigned by the statement directly above it. For example, `x = f();` followed by `if (x) …` is not reported. Only the statement directly above counts (comment lines are skipped), only plain names count (`self.x = f()` does not), and only the condition is searched, not the body.

**Guards.** With `guards: true`, the after rule also treats a braceless `if` as a block when every branch of it is a `return`, `throw`, `continue` or `break`, as in `if (!user) return null;`. The statement after the guard then gets a blank line. Consecutive guards stay together, and the line goes after the last one. A braceless `if` whose body does not exit (`if (x) doSomething();`) is left alone. This works on TypeScript/JavaScript, C# and C++. Python and Rust have no braceless `if`, and a Swift `guard` always has braces, so it is already a block. With `guards: true` on the before rule, a guard directly below another guard needs no blank line either. The first guard still gets one above it, and an `if` with a braced body after a guard is still separated. Set it on both rules to keep a run of guards as one paragraph:

```ts
const user = load(id);

if (!user) return null;
if (!user.active) return null;

return user.name;
```

Without it, the before rule asks for a blank line between the two guards, unless the setup exception pairs them.

**Autofix.** `klint --fix` inserts one empty line with the line ending of the line above it, and changes nothing else. A second run changes nothing.

**Not checked.** A file with a syntax error gets no report and no fix. A braceless body (`if (a) return 1;`) is not a block for the after rule unless `guards: true`. `do…while` and `repeat…while` are never reported by the after rule. A statement that shares its line with the previous statement is not reported, because the fix would have to split that line. Expression forms are not statements: `let x = if …` and `let r = match …` in Rust, `let x = if …` in Swift, a C# switch expression, and control flow inside a call are never reported. A Python docstring is documentation, not a statement, so the statement after it counts as first in its block. A C# preprocessor line (`#region`, `#if`, `#pragma`, …) or a Swift `#if`/`#elseif`/`#else`/`#endif` line separates statements like a blank line, so neither rule inserts a line next to one.

### Cognitive complexity

`cognitive-complexity` reports every function whose cognitive complexity is above its `warn` or `error` limit, in TypeScript/JavaScript, Python, Swift, Rust, C# and C++. It is opt-in and has no fix. It scores like SonarSource's own implementation, `eslint-plugin-sonarjs` 3.0.5 rule S3776 (the SonarSource Cognitive Complexity model, G. Ann Campbell 2017), for every language, so a TypeScript function gets the same score as in SonarJS.

```yaml
rules:
  core:
    cognitive-complexity: error
```

```yaml
rules:
  core:
    cognitive-complexity: {warn: 10, error: 20}
```

```yaml
rules:
  core:
    cognitive-complexity:
      - {error: 15}
      - {warn: 10, error: 20, include: ["scripts/**"]}
```

- `warn` and `error` are integers of at least 1; set either or both. A bare `error` or `warn` uses the default, 15. A function is reported when its score is **greater than** the limit. Any other value (0, a negative number, a fraction, a string) gives one `klint/config` warning naming the rule and the value, and that entry is ignored.
- One diagnostic per function, at the highest level it exceeds (a function exactly at a limit does not exceed it). `error` below `warn` gives one `klint/config` warning on the rule line and the rule runs with `error` only; `error` equal to `warn` is valid and does the same.
- A list sets limits per glob. Each entry takes `warn`, `error` and `include`. The last entry whose `include` matches a file wins; entries do not merge; a file no entry matches is not checked; an empty list turns the rule off.
- The old `{max, severity}` form is still read with today's behaviour. In a v2 config it gives one `klint/config` warning on the rule line: ``max` and `severity` on cognitive-complexity are the old form — run `klint migrate` to upgrade it in place.`` Mixing old and new keys in one object gives one warning, and the new keys apply.
- The message has the form ``Function `big` has cognitive complexity 16 (max 15) — split it into smaller functions.``, where `max` is the limit exceeded. The name is the declared name. For an anonymous function assigned to a variable or property it is that name. Otherwise it is `<anonymous>`. The line is the function's first line.
- Each function starts at 0. Top-level code is not scored.

**Migrating the old form.** `klint migrate` (and `klint --fix`) rewrites the old form as follows, and `klint migrate --check` exits 1 while any of it is left:

| old | new |
|---|---|
| `{max: M}` or `{max: M, severity: error}` | `{error: M}` |
| `{max: M, severity: warn}` | `{warn: M}` |
| `{max: M, severity: off}` | `off` |
| `{severity: S}` (no `max`) | `{S: <default>}`, i.e. `{error: 15}` / `{warn: 50}`; `off` → `off` |
| `include`, `skipBlankLines` | kept unchanged in the same object |

**Scoring.** "Nesting" is how deep a construct sits: nesting is added by each enclosing `if`, loop, `switch`, `catch`, `guard` and `let … else` body; a nested function starts again at 0. Only a construct's body is nested: its condition, loop head, `switch` value or ternary test sits at the construct's own nesting. For example, in `if (a ? b : c) {}` the ternary adds 1, not 2.

| Increment | TypeScript / JavaScript | Python | Swift | Rust | C# | C++ |
|---|---|---|---|---|---|---|
| +1 plus nesting: `if` | `if` | `if` | `if` | `if`, `if let` | `if` | `if` |
| +1, no nesting: `else if` (its body is nested like the `if` body) | `else if` | `elif` | `else if` | `else if` | `else if` | `else if` |
| +1 plus nesting: ternary | `?:` | `x if c else y` | `?:` | — | `?:` | `?:` |
| +1 plus nesting: switch / match | `switch` | `match` | `switch` | `match` | `switch` statement, `switch` expression | `switch` |
| +1 plus nesting: loops | `for`, `for…in`, `for…of`, `while`, `do…while` | `for`, `while` | `for`, `while`, `repeat…while` | `for`, `while`, `while let`, `loop` | `for`, `foreach`, `while`, `do` | `for`, range `for`, `while`, `do` |
| +1 plus nesting: `catch` | `catch` | `except` | `catch` | — | `catch` | `catch` |
| +1 plus nesting: `guard`, `let … else` (its `else` body is nested) | — | — | `guard` | `let … else` | — | — |
| no increment: nested function (scored on its own, starting at nesting 0) | arrow, function expression, function declaration, method | `lambda`, `def` | closure | closure | lambda, local function, anonymous method | lambda |
| +1, no nesting: plain `else` (not `else if`/`elif`) | `else` | `else` of `if`, `try`, `for`, `while` | `else` | `else` | `else` | `else` |
| +1: labeled `break` / `continue`, `goto` | `break label`, `continue label` | — | `break label`, `continue label` | `break 'label`, `continue 'label` | `goto` | `goto` |
| +1 per run of `&&` (see below); `\|\|`, `or`, `??` add nothing | `&&` | `and` | `&&` | `&&` | `&&`, pattern `and` | `&&`, `and` |
| +1: comprehension `if` | — | comprehension `if` | — | — | — | — |
| +1: guard on a case or arm | — | — | `case … where` | match-arm guard | `when` clause | — |

Logical operators form one sequence per expression, read in source order through parentheses; negation, calls and other expressions start a new sequence. Each `&&` (`and`) scores +1 unless the operator before it in the sequence is also `&&`. `||`, `or`, `??` and pattern `or` add nothing but end a run: `a && b || c` is 1, `a && (b || c) && a` is 2, `a && (b && c)` is 1, and `a ?? b ?? c` is 0. Negation (`!`, `not`) adds nothing. In TypeScript/JavaScript, a short-circuit directly inside a JSX expression that uses one operator and has no ternary operand (`{a && <X/>}`, `{a && b && <X/>}`) adds nothing; a mixed one (`{a && b || <X/>}`) is counted as usual. A function used as a branch of a conditional expression (`a ? () => {…} : b` in TypeScript/JavaScript and C#, a Swift closure in a ternary, `(lambda: …) if a else b` in Python) is scored on its own from nesting 0 like any nested function, and every later construct in the enclosing function that adds "plus nesting" in the table above scores one more.

It adds nothing for `try` itself, `finally`, `return`, `throw`, recursion, Rust `?`, Python `with`, Swift `do` without `catch`, an `if let` or `while let` beyond the `if` or `while`, optional chaining `?.`, assignment operators `||=`, `&&=`, `??=`, and a Rust `let` without `else`.

**Differences from the Sonar paper.** SonarJS, and so klint, departs from the 2017 paper in one place: `||` (Python `or`, C# pattern `or`, C++ `or`) adds nothing; the paper counts it.

**Differences from Biome 2.6.5.** Biome's `noExcessiveCognitiveComplexity` differs from SonarJS in four ways, and klint follows SonarJS:

- `else if` gets no nesting increment (Biome adds it).
- `??` adds nothing (Biome counts it).
- `||` adds nothing (Biome counts it).
- Biome 2.6.5 lowers the nesting level of the code after a plain `else` (an unbalanced decrement). That is a Biome bug; klint keeps the nesting.

**Differences from clang-tidy.** clang-tidy's [`readability-function-cognitive-complexity`](https://clang.llvm.org/extra/clang-tidy/checks/readability/function-cognitive-complexity.html) implements the Sonar spec for C++. klint follows SonarJS instead, and differs from that check's documentation in two ways:

- `||` and `or` add nothing (clang-tidy counts sequences of them).
- A lambda is scored on its own from nesting 0 (clang-tidy lists a lambda as raising the nesting of the code inside it).

A nested function (closure, lambda, arrow, local function) is scored and reported on its own and does not add to the outer function.

**What counts as a function.** TypeScript/JavaScript: `function` declarations and expressions, arrow functions, methods (including getters and setters), generator functions. Python: `def` and `lambda`. Swift: `func`, `init`, `deinit`, closures, computed getters and setters. Rust: `fn` items and closures. C#: methods, constructors, destructors, local functions, lambdas, anonymous methods, property and indexer accessors, operators and conversion operators. C++: function definitions (methods, out-of-line `Foo::bar` definitions, destructors, operators, templates) and lambdas, named by their declarator or, for a lambda, by the variable it initialises.

**Not checked.** Rust macro bodies are opaque token trees, so code inside a macro call is not scored. Code inside a Python decorator does not count toward the decorated function; a lambda there is scored on its own. A file with a syntax error gets no diagnostic. A Swift computed property without an explicit `get` is not a function. Bodyless declarations are never reported: TypeScript method signatures, Swift protocol requirements and Rust trait signatures are not functions at all, and C# interface and abstract members and C++ declarations, `= default` and pure virtual functions have nothing to score, so they score 0, which can never exceed `max`. In C++, code in an `#if`, `#ifdef`, `#elif` or `#else` branch inside a function body is not scored, because tree-sitter parses every branch without knowing which one compiles; a block around a whole function, such as an include guard, does not hide it. A lambda in such a branch is still scored on its own. clang-tidy's `readability-function-cognitive-complexity` runs after the preprocessor and scores the branch that compiles, so klint can report a lower score for such a function.

### Function length

`function-length` reports every function whose body has more lines than its `warn` or `error` limit, in TypeScript/JavaScript, Python, Swift, Rust, C# and C++. It is opt-in and has no fix. It counts with Biome 2.6.5's `noExcessiveLinesPerFunction` algorithm in every language, so a TypeScript function gets the same count as in Biome.

```yaml
rules:
  core:
    function-length: error
```

```yaml
rules:
  core:
    function-length: {warn: 60, error: 80, skipBlankLines: true}
```

```yaml
rules:
  core:
    function-length:
      - {error: 50}
      - {warn: 60, error: 80, include: ["scripts/**"]}
```

- `warn` and `error` are integers of at least 1; set either or both. A bare `error` or `warn` uses the default, 50. A function is reported when its count is **greater than** the limit. Any other value (0, a negative number, a fraction, a string) gives one `klint/config` warning naming the rule and the value, and that entry is ignored.
- One diagnostic per function, at the highest level it exceeds (a function exactly at a limit does not exceed it). `error` below `warn` gives one `klint/config` warning on the rule line and the rule runs with `error` only; `error` equal to `warn` is valid and does the same.
- A list sets limits per glob. Each entry takes `warn`, `error`, `include` and `skipBlankLines`. The last entry whose `include` matches a file wins; entries do not merge; a file no entry matches is not checked; an empty list turns the rule off.
- The old `{max, severity}` form is still read with today's behaviour. In a v2 config it gives one `klint/config` warning on the rule line: ``max` and `severity` on function-length are the old form — run `klint migrate` to upgrade it in place.`` Mixing old and new keys in one object gives one warning, and the new keys apply.
- `skipBlankLines` is a boolean, default `false`. Any other value gives one `klint/config` warning naming the rule and the value, and the rule uses `false`.
- The message has the form ``Function `big` has 51 lines (max 50) — split it into smaller functions.``, where `max` is the limit exceeded. The name is the declared name, the same rule as `cognitive-complexity`. The line is the function's first line.

**Migrating the old form.** `klint migrate` (and `klint --fix`) rewrites the old form as follows, and `klint migrate --check` exits 1 while any of it is left:

| old | new |
|---|---|
| `{max: M}` or `{max: M, severity: error}` | `{error: M}` |
| `{max: M, severity: warn}` | `{warn: M}` |
| `{max: M, severity: off}` | `off` |
| `{severity: S}` (no `max`) | `{S: <default>}`, i.e. `{error: 15}` / `{warn: 50}`; `off` → `off` |
| `include`, `skipBlankLines` | kept unchanged in the same object |

**Counting.** Only the body counts, not the signature line, decorators or attributes. Every line break before a token in the body counts, except a break before `{` or `}`, so lines that hold only braces (and `};`) do not count. Comment lines and blank lines count. With `skipBlankLines`, a run of blank lines adds nothing beyond the line it leads to. A multi-line string or template counts once. Blank lines before the closing brace do not count. A nested function's lines count toward its parent, and the nested function is also checked on its own. Python counts each statement's line (there are no braces), and docstrings count.

**What counts as a function.** The same list as `cognitive-complexity` (see above), but getters and setters are excluded in every language: TypeScript `get` and `set` methods, Swift computed getters and setters, and C# property and indexer accessors. `cognitive-complexity` does check those.

**Not checked.** Bodyless declarations, and files with a syntax error.

### Naming convention

`naming-convention` checks the names of functions and classes. It is opt-in.

```yaml
rules:
  core:
    naming-convention: error
```

| Language | Functions | Classes and types |
|---|---|---|
| TypeScript/JavaScript | camelCase or PascalCase; top-level ones may also be UPPERCASE | PascalCase |
| Python | snake_case | PascalCase |
| Rust | snake_case | PascalCase (structs, enums, traits, unions, type aliases) |
| C# | PascalCase (methods) | PascalCase (classes, structs, interfaces, records, enums) |
| Swift | camelCase | PascalCase (classes, structs, enums, protocols) |

- TypeScript/JavaScript follows Biome 2.6.5's `useNamingConvention` defaults with strict case, so `HTTPClient` and `getHTTP` are reported (`HttpClient`, `getHttp`). A name starting with `_` is skipped, `$` is ignored at either end, and names must be ASCII. Other languages allow acronyms such as `HTTPServer` and `IDisposable`.
- Leading and trailing `_` are ignored everywhere, as are Rust's `r#`, C#'s `@` and Swift's backticks. Python's unittest hooks (`setUp`, `tearDown`, `setUpClass` and the rest) are skipped.
- The message names the convention and a suggested name: ``Function name `get_user` should be camelCase, PascalCase or UPPERCASE — rename it to `getUser`.``
- `klint --fix` renames a TypeScript/JavaScript function or class declaration and every reference to it in the same file; `{ get_user }` becomes `{ get_user: getUser }`. This fix is unsafe: `--fix=safe` skips it. There is no fix when the name is exported, when the new name is already used in the file, or when the name appears in a destructuring shorthand or an export list. Other languages get no fix.

## Sonar rules (`rules.sonar`)

`recommended: true` enables these rules. Override each one under `rules.sonar` by its name without the prefix.

| Rule | Description |
|------|-------------|
| `sonar/prefer-string-replaceall` | Prefer `replaceAll()` when replacing every string occurrence |
| `sonar/prefer-string-raw-regexp` | Prefer `String.raw` for regex strings where escaping is easy to misread |
| `sonar/prefer-string-raw` | Prefer `String.raw` for escape-heavy strings |
| `sonar/prefer-nullish-coalescing-assign` | Prefer `??=` for nullish assignment patterns |
| `sonar/no-single-char-class` | Avoid regex character classes with a single character |
| `sonar/prefer-at` | Prefer `.at()` for relative index access |

## Experimental rules (`rules.experimental`)

Rules under trial live under `rules.experimental`:

```yaml
rules:
  recommended: true
  experimental:
    no-date-equality: error
    no-floating-promise: warn
```

- **Opt-in.** A rule runs only when it is listed under `rules.experimental` with `error`, `warn`, or `{severity, include}`. `recommended: true` never enables one.
- **Wrong group.** An experimental rule listed under `rules.core` or `rules.sonar`, or a core or sonar rule listed under `rules.experimental`, gives one `klint/config` warning and is ignored.
- **Plain ids.** Ids have no `experimental/` prefix in output, the JSON output, `.klint/stats.json` and `klint stats`. Ids and suppressions stay the same when a rule is promoted to `core`.
- **Same-file checks.** These rules use no type information and have no autofix. `no-date-equality` and `no-floating-promise` stay silent unless the file proves the case; `polynomial-complexity` is a heuristic.

### `no-date-equality`

Reports `==`, `===`, `!=` and `!==` when both operands are provably `Date` objects, because these compare identity, not time.

Reported:

```ts
const a = new Date(1);
const b = new Date(2);
a === b;
new Date(1) !== new Date(2);
```

Not reported:

```ts
let c = new Date(1);
c === a; // let binding
function f(d: Date) { return d === a; } // parameter
x.created === y.created; // property
a < b; // relational operator
a === null; // null comparison
```

### `no-floating-promise`

Reports an expression statement that drops a promise the file provably created.

Reported:

```ts
async function f() {}
f();
new Promise((resolve) => resolve(1));
Promise.all([]);
Promise.resolve(1).then((x) => x);
Promise.resolve(1).finally(() => {});
```

Not reported:

```ts
await f();
return f();
void f();
const p = f();
g(f());
f().catch(() => {});
f().then((x) => x, () => {});
obj.f();
```

### `polynomial-complexity`

Reports a loop nest whose iteration count grows like n^k in the size of one input, where k is `degree` (default 2). Works on TypeScript/JavaScript, Python, Rust, C#, Swift and C++.

```yaml
rules:
  experimental:
    polynomial-complexity: warn
    # or: {severity: warn, degree: 3, unrelated: true}
```

- `degree`: the lowest degree to report, an integer of at least 2. Defaults to 2. Any other value gives one `klint/config` warning and uses 2.
- `unrelated`: `true` also counts loops over unrelated or unknown collections (n·m, `while` loops). Defaults to `false`.

A nest gets one finding, at its innermost loop: ``This loop nest is O(n^2) over `xs` (2 nested passes) — index it with a Set/Map or sort once.``

Reported:

```ts
for (const a of xs) for (const b of xs) {}               // same array
for (let i = 0; i < n; i++) for (let j = 0; j < i; j++) {} // triangle
for (const a of xs) xs.forEach((b) => {});              // iteration method
for (const a of xs) if (xs.includes(a)) {}              // also indexOf, find, filter, some
for (const x of xs) if (!out.includes(x)) out.push(x);  // dedup by array
for (const x of xs) acc = [...acc, x];                   // also acc = acc.concat(x)
xs.reduce((acc, x) => [...acc, x], []);                  // also {...acc, [k]: v}
```

```python
for a in xs:
    for b in xs: ...
[(a, b) for a in xs for b in xs]
sum(lists, [])  # Ruff RUF017
```

Rust (`for x in &xs`, `xs.iter().any(...)`, `xs.contains(x)`, `acc = [acc, v].concat()`), C# (`foreach`, index `for`, LINQ `Any`/`Where`/`First`/`Select`/`ForEach`, `Contains`, `IndexOf`, `acc = acc.Concat(x).ToList()`) Swift (`for x in xs`, `forEach`/`map`/`filter`, `contains`, `firstIndex(of:)`, `acc = acc + [x]`) and C++ (range `for`, index and iterator `for`, `std::` and `std::ranges::` `find`/`find_if`/`count`/`any_of`/`all_of`/`none_of`/`for_each`) follow the same model.

Not reported:

```ts
for (const a of xs) for (const b of ys) {}        // n·m over unrelated inputs, unless unrelated: true
for (const u of users) for (const r of u.roles) {} // walks each user's roles: linear in the total
for (const x of xs) if (["a", "b"].includes(x)) {} // literal receiver
for (const x of xs) if (seen.has(x)) {}            // Set/Map lookup
for (const a of xs) { const f = () => xs.includes(a); } // nested function that is not a callback
xs.filter(isOk).map(toId);                         // chained passes run one after another
```

Limits:

- **Heuristic, no data-flow proof.** Two collections are related when they share a root name (`xs`, `this.rows`), when an inner index loop is bounded by an outer counter, or when the scanned array is filled with `push`/`append`/`Add`/`push_back` inside the loop. A collection the same loop also takes items out of (`pop`, `shift`, `popleft`, `clear`, `RemoveAt`, `removeLast`, `pop_back`, `erase` and the like) is treated as a stack or queue the loop keeps small, so a scan of it is not tied to the loop. In C++, a container declared inside the loop body (`std::set<int> seen;`) starts empty on every pass, so filling it there does not tie it to that loop either. An alias (`const rows = data.rows`) is not followed, and a name rebound to a small collection is still counted.
- **No types.** `x in list` in Python is skipped because `in` on a dict or set is O(1). A hidden scan counts only when its receiver is linked to the loop, so a string's `includes` stays silent (unless `unrelated: true`, which counts it as n·m). A window such as `xs.slice(i, i + k)` or `xs[i:j]` is not the whole collection. In C++, member `find`/`count`/`contains` are skipped because they are usually `map` or `set` lookups, an unqualified `find(...)` counts only when its first argument is `xs.begin()` or `xs.cbegin()`, and `s = s + x` is not counted as a copy because it is usually arithmetic.
- **Misses** recursion and calls into other functions: each function is checked on its own.
- **C# and Swift** are tuned on tests only; TypeScript and Rust were also tuned on klint's and PAL's own code, where every finding at the default settings was a real n² (mostly deduplication through an array). C++ was also tuned on 621 open-source C++ files, where the one finding at the default settings was a real n² (an `i`/`j` triangle). `unrelated: true` is much noisier.

## Agent and CI Integration

Agent hooks should run klint with `--reporter=json` so violations are machine-readable, and with `--hook` so [`klint stats`](#stats) can tell hook runs apart from direct ones.

```ts
// .agents/hooks/klint.ts
import { runHook } from "./run-hook";

const exitCode = runHook(["npx", "klint", "--reporter=json", "--hook"]);
process.exit(exitCode);
```

In CI, run the same command you use locally:

```sh
npm ci
npx klint
```

The important contract is simple: klint exits `0` when the project is clean, `2` when blocking errors exist, and can emit JSON for agents that need structured feedback.

## How It Fits

klint is not a replacement for Biome, oxlint, ESLint, knip, or TypeScript itself.

- Use TypeScript for type correctness.
- Use Biome or oxlint for fast syntax and style checks.
- Use knip for unused files and exports.
- Use klint for architecture, agent constraints, and project policy.

The goal is a small, sharp gate: the rules your project cannot afford to leave as prose.
