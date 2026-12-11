# nudge

One small binary that makes every coding agent follow the same three rules,
configured once:

- **Format** each file right after the agent edits it.
- **Check** the files the agent edited before it stops: lint, types and schemas.
  Problems send the agent back once; if they remain at the next stop, nudge only
  warns you.
- **Deny** shell commands that match a regex, with a reason the agent reads.

nudge installs no tools and ships no defaults. You turn tools on in your config
and install them however you like; each reads its own config file, the same one
your editor uses. A tool that isn't installed is a warning for you, never a
block. Inside a hook nudge always exits 0, so a broken check can't wedge a
session.

Supported harnesses: Claude Code, and Antigravity (agy CLI and IDE). The
Antigravity adapter follows Antigravity's hook docs but hasn't run on a real
session yet.

## Install

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/arvinduh/nudge/releases/latest/download/nudge-cli-installer.sh \
  | INSTALLER_NO_MODIFY_PATH=1 sh
```

This puts one file at `~/.local/bin/nudge` and touches nothing else, so make
sure `~/.local/bin` is on your `PATH`.

- Update: `nudge update`
- Uninstall: `rm ~/.local/bin/nudge` (and `~/.config/nudge/` if you're done with
  the config)

## Config

nudge reads `$XDG_CONFIG_HOME/nudge/nudge.toml`, falling back to
`~/.config/nudge/nudge.toml`. With no file, nothing is checked. The `#:schema`
line gives taplo and VS Code completion and validation.

```toml
#:schema https://raw.githubusercontent.com/arvinduh/nudge/main/config.schema.json

# Tools to run; a tool absent from this table (or set to `false`) never runs.
[tools]
rustfmt = { toolchain = "nightly" }
clippy = { deny_warnings = true }
ruff = { fix = true } # fix what it can, report the rest
ty = true
biome = true
oxlint = true
taplo = true
tsc = true
svelte-check = true
schema = true

# Any other tool.
[[command]]
files = ["*.sh"]
check = "shellcheck {files}"

[[deny]]
match = '\bgit push\b.*\s(--force|-f)(\s|$)'
reason = "Rewrites shared history. Use --force-with-lease on your own branch."
```

| Tool          | Files                       | On edit  | At stop            |
| ------------- | --------------------------- | -------- | ------------------ |
| rustfmt       | `.rs`                       | format   |                    |
| clippy        | `.rs`                       |          | lint, per crate    |
| ruff          | `.py` `.pyi`                | format   | lint               |
| ty            | `.py` `.pyi`                |          | types              |
| biome         | JS, TS, JSON, CSS, MD, YAML | format   | lint               |
| oxlint        | JS, TS                      |          | deprecated APIs    |
| taplo         | `.toml`                     | format   |                    |
| tsc           | `.ts` `.mts` `.cts` `.tsx`  |          | types, per project |
| svelte-check  | `.svelte`                   |          | types, per project |
| schema        | JSON, JSONC, YAML, TOML     |          | schema, see below  |
| `[[command]]` | your globs                  | `format` | `check`            |

- Tools run from each file's project root (the nearest folder holding `.git`,
  else the session's folder), so they find the project's own config. A project's
  pinned copy wins over `PATH`: `.venv/bin` for ruff and ty, `node_modules/.bin`
  for biome, oxlint, tsc and svelte-check.
- `fix = true` (ruff, biome) applies safe fixes first, then reports the rest.
  What blocks is what each tool calls an error; clippy's warnings count only
  with `deny_warnings`. Tools that check a whole project (clippy, tsc,
  svelte-check) report only problems in the files the agent edited.
- tsc runs `--noEmit` from the nearest `tsconfig.json` above each edited file.
  A file with none is skipped, and so is a project with a `svelte.config.*`,
  which svelte-check covers. A project without `tsc` but with `tsgo` uses
  that.
- oxlint runs type-aware with `typescript/no-deprecated`, like an editor's
  strikethrough. It needs `oxlint-tsgolint` beside it; without that the check
  is skipped with a warning. A project's own oxlint config keeps its other
  rules; without one, only deprecations are checked, so biome's lint isn't
  repeated. `.svelte`, `.vue` and `.astro` files aren't covered yet.
- biome doesn't understand YAML frontmatter in Markdown, so nudge formats only
  the body of a `.md` file that starts with `---` and leaves the frontmatter
  byte for byte. Such files are linted without fixes.
- The agent sees one line per problem, `path:line:col rule: message`, capped at
  30 lines with a count per rule of the rest.
- At stop, nudge checks every file the agent edited since its last clean stop.
  It keeps that list in the system temp folder, per session, so it needs no git.
  Edits made through shell commands aren't seen.
- `[[command]]` runs `format` after edits and `check` at stop. `{files}` becomes
  the matching paths; without it the command runs once per project. No shell
  runs it. A non-zero `check` blocks with its output.
- `[[deny]]` refuses a shell command whose text matches `match` and shows the
  agent `reason`. Write regexes in single quotes so TOML keeps the backslashes.
  It binds agents only; your own shell is never checked.

An unknown tool under `[tools]`, such as one from a newer nudge, is ignored
with a warning. Other unknown keys, bad globs and bad regexes are errors: in a
hook, nudge reports them to you and skips all checks until they're fixed, but
still enforces every `[[deny]]` entry it can read.

### Schema check

Each edited JSON, YAML and TOML file is validated against a schema found the way
VS Code finds one: an in-file pointer first (`"$schema"` in JSON, `#
yaml-language-server: $schema=<url>` in YAML, `#:schema <url>` in TOML), then
the [SchemaStore](https://www.schemastore.org) catalog by file name. Files with
neither are skipped silently. The catalog and schemas are cached in the system
temp folder for a week; offline with no cache, the file is skipped with a
warning for you. Once a file is valid, keys the schema marks `"deprecated":
true` (such as Cargo's `default_features`) get a warning for you, never a
block.

## Hooks

`nudge hooks claude` and `nudge hooks antigravity` print the settings snippet
that registers nudge: paste it into `~/.claude/settings.json` or
`~/.gemini/config/hooks.json`. nudge answers three events: before the agent's
shell tool runs, after a tool edits a file, and when the agent stops.

Antigravity's replies have no field for a note to you, so nudge prints its
warnings, such as a failed format or a missing tool, on stderr instead; the
stop check still catches what formatting missed.

## By hand

`nudge fmt [PATH]...` and `nudge lint [PATH]...` run the same tools as the hooks
on files or directories (default: the current one), skipping `.git` and what
`.gitignore` excludes. They exit 0 when clean, 1 on problems, and 2 when the
only trouble was a missing tool or a skipped file.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo run -q -- schema > config.schema.json
```

| Path                  | Package             | Owns                                      |
| --------------------- | ------------------- | ----------------------------------------- |
| `src/`                | `nudge-cli`         | CLI: arguments, stdin, stdout, exit codes |
| `crates/nudge`        | `nudge`             | Config, events to checks, edit list       |
| `crates/hooks`        | `nudge-hooks`       | Portable hook state machine and bridges   |
| `crates/claude`       | `nudge-claude`      | Claude Code hook JSON codecs              |
| `crates/antigravity`  | `nudge-antigravity` | Antigravity hook JSON codecs              |
| `crates/tools`        | `nudge-tools`       | Tool adapters and the schema check        |

`nudge-hooks` and `nudge-tools` know nothing about each other or about nudge.
`config.schema.json` comes from the config types in
`crates/nudge/src/config/raw.rs`; CI fails if it is stale.

To rename the tool, change `NAME` in `crates/nudge/src/lib.rs`, the workspace
package names, and this README.

Releases are built by [dist](https://github.com/axodotdev/cargo-dist): bump
`version` in `Cargo.toml`, merge, and push a plain `x.y.z` tag.
