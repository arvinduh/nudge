# Sample hook payloads

Each `<harness>/<name>.json` is one hook payload. When `nudge hook <harness>`
prints something for it, `<name>.out` next to it holds that stdout; a sample
with no `.out` must print nothing. They cover every event the `nudge-claude` and
`nudge-antigravity` crates model, plus every tool whose input nudge reads, so
CI notices if either crate stops decoding a documented payload.

```bash
cargo build
samples/check.sh target/debug/nudge
```

`check.sh` runs each sample with a fresh `XDG_CONFIG_HOME` and `TMPDIR`. The
config is [`nudge.toml`](nudge.toml): one deny rule and no tools, so every
answer is the same on any machine. A sample with its own `.toml` beside it runs
with that config instead, such as the deny samples whose config is newer than
nudge or broken. The script fails when an answer differs from
its `.out`, or when nudge reports a payload as unreadable. After an intended
change in nudge's answers, run it with `--bless` to rewrite the `.out` files
(it removes the `.out` of a sample that now prints nothing), then review the
diff.

## Antigravity samples are from the docs

nudge hasn't run on a real Antigravity session yet, so every
`antigravity/*.json` is built from the examples in Antigravity's hook docs, not
captured. Replace them with real payloads: register a hook that logs its stdin,
for example `"command": "tee -a /tmp/agy-hooks.jsonl"`, run an agy session that
runs a command, writes and edits a file, and stops, then split the log into one
file per event.

## Sources

Docs as of 2026-12-11. Variants keep the docs' payload for their event and
change only the tool, following the tool's documented arguments.

- `claude/SessionStart.json`: https://code.claude.com/docs/en/hooks#sessionstart-input
- `claude/InstructionsLoaded.json`: https://code.claude.com/docs/en/hooks#instructionsloaded-input
- `claude/UserPromptSubmit.json`: https://code.claude.com/docs/en/hooks#userpromptsubmit-input
- `claude/PreToolUse.json`: https://code.claude.com/docs/en/hooks#common-input-fields
- `claude/PreToolUse-Bash-deny.json`: https://code.claude.com/docs/en/hooks#bash
- `claude/PreToolUse-Bash-deny-unknown-tool.json`,
  `claude/PreToolUse-Bash-deny-broken-config.json`: the deny payload, run with
  the `.toml` beside each, so the deny holds when the config is newer or broken
- `claude/PreToolUse-PowerShell.json`: https://code.claude.com/docs/en/hooks#powershell
- `claude/PermissionRequest.json`: https://code.claude.com/docs/en/hooks#permissionrequest-input
- `claude/PostToolUse.json`: https://code.claude.com/docs/en/hooks#posttooluse-input
- `claude/PostToolUse-Edit.json`: https://code.claude.com/docs/en/hooks#edit
- `claude/PostToolUse-NotebookEdit.json`: https://code.claude.com/docs/en/agent-sdk/typescript#notebookedit
- `claude/PostToolUseFailure.json`: https://code.claude.com/docs/en/hooks#posttoolusefailure-input
- `claude/Notification.json`: https://code.claude.com/docs/en/hooks#notification-input
- `claude/SubagentStart.json`: https://code.claude.com/docs/en/hooks#subagentstart-input
- `claude/SubagentStop.json`: https://code.claude.com/docs/en/hooks#subagentstop-input
- `claude/Stop.json`: https://code.claude.com/docs/en/hooks#stop-input
- `claude/PreCompact.json`: https://code.claude.com/docs/en/hooks#precompact-input
- `claude/PostCompact.json`: https://code.claude.com/docs/en/hooks#postcompact-input
- `claude/SessionEnd.json`: https://code.claude.com/docs/en/hooks#sessionend-input
- `claude/Interrupt.json`: https://code.claude.com/docs/en/hooks#interrupt-input
  (not modelled, so it must decode as an unknown event and print nothing)
- `antigravity/SessionStart.json`: https://antigravity.google/docs/hooks#sessionstart
- `antigravity/PreToolUse.json`: https://antigravity.google/docs/hooks#pretooluse
- `antigravity/PreToolUse-deny.json`: https://antigravity.google/docs/hooks#pretooluse
- `antigravity/PostToolUse.json`: https://antigravity.google/docs/hooks#posttooluse
- `antigravity/PostToolUse-write_file.json`: https://antigravity.google/docs/hooks#file-and-directory-operations
- `antigravity/PostToolUse-edit_file.json`: https://antigravity.google/docs/hooks#file-and-directory-operations
- `antigravity/PreInvocation.json`: https://antigravity.google/docs/hooks#preinvocation
- `antigravity/PostInvocation.json`: https://antigravity.google/docs/hooks#postinvocation
- `antigravity/Stop.json`: https://antigravity.google/docs/hooks#stop
