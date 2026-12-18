# rust-skeleton

Micro (track B). Crate `wardvcs`, binary `ward`, CI gate.

## Why

Every v0.1 component (#3-#12) needs a buildable crate and a green CI gate before code lands.

## What changes

- `Cargo.toml` (crate `wardvcs`, bin `ward`) + minimal `src/main.rs` (`ward --version`).
- `.forgejo/workflows/ci.yml`: fmt + clippy (`-D warnings`) + test on push.
- Sample `.ward/config.toml` (gate command, tree-sitter language, sandbox allowlist keys), syntax-validated only.

## Non-goals

No daemon (#3), no agent CLI surface (#4), no ward parsing (#8).

## Merge Danger

Door: two-way; Blast Radius: low (new files only).
