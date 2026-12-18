# Handoff — rust-skeleton

- Branch: `change/rust-skeleton` (pushed, PR #16 → main, open)
- Commits: fca0e1f (crate+bin+--version) → 948148b (ci.yml) → a9f1b9d (.ward/config.toml) →
  08a9017 (task-3 done) → 52bb11a (fix 1: rust:1-bookworm + native git checkout) →
  e9fe2a9 (runner-gap note on task 2).
- Gate evidence (local, 2026-12-18): `cargo build` + `./target/debug/ward --version` OK;
  `cargo fmt --check` clean; `cargo clippy -q -- -D warnings` 0 warnings; `cargo test -q` 1
  passed; `.ward/config.toml` parses (tomllib) with gate.command / tree_sitter.language /
  sandbox.allowlist present.
- Open: task 2 CI-run half unverifiable — no act_runner registered on the Forgejo instance
  (devops step); tasks.md carries the note, checkbox stays open.
- Acceptance: owner's word, after the PR merges (per project card rules).