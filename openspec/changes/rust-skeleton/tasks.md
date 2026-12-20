# Tasks — rust-skeleton

- [x] Crate scaffold
  Scope: `Cargo.toml`, `src/main.rs`
  Done when: `cargo build` produces `target/debug/ward` and `ward --version` prints a version.
  Verify: `cargo build && ./target/debug/ward --version` (negative: remove `[[bin]]` and the build fails).
- [ ] CI workflow
  Scope: `.forgejo/workflows/ci.yml`
  Done when: a push runs fmt, clippy `-D warnings`, and test; any of them red turns the run red.
  Verify: push the branch, watch the run (negative: locally `cargo clippy -- -D warnings` on a file with an unused import exits non-zero).
  Note (2026-12-18, updated 2026-12-20): runner gap resolved — ward runs on the global runners
  (label ubuntu-24.04, same as all repos); the dedicated ward-ci-runner is removed by the owner.
  The three gate commands pass
  locally on this branch (fmt clean, clippy 0 warnings, test 1 passed). Checkbox stays open
  until the CI-run evidence exists.
- [x] Sample ward config
  Scope: `.ward/config.toml`
  Done when: keys `gate.command`, `tree_sitter.language`, `sandbox.allowlist` present with example values; file parses as TOML.
  Verify: `python3 -c "import tomllib; tomllib.load(open('.ward/config.toml','rb'))"` (negative: drop a closing bracket and the parse raises).
