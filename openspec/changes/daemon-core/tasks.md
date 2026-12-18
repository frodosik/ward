# Tasks — daemon-core

Blocked by: #2 (crate `wardvcs` + CI gate must land first; every task below assumes `cargo build`
and `cargo test` work). Owner: coder.

- [ ] 1. jj adapter foundation (WorkspaceEngine trait, pinned jj-lib)
  Requirement: daemon-core — All jj mutations are serialized (executor substrate).
  Scope: `Cargo.toml` (exact jj-lib pin), `src/jj/` (new): `WorkspaceEngine` trait per design D1
  (create_workspace, list_workspaces, op_head, snapshot) + jj-lib implementation.
  Contract: jj-lib pinned to `0.48` (design D1); typed results; failures return `WardError` with
  an actionable message, never panic.
  Done when: a test adds a workspace through the trait in a temp repo (directory created outside
  the repo) and reads op_head successfully.
  Verify: `cargo test jj_adapter` (negative: op_head on a non-repo directory returns Err, not a
  panic).
  Depends on: —; Owner: coder.

- [ ] 2. State store: schema, WAL, state/cache split
  Requirement: state-store — all three requirements.
  Scope: `src/state/` (new), `Cargo.toml` (rusqlite bundled per design D4).
  Contract: state.db tables per §6.4 rows assigned to state.db (tickets, inbox, cursors, registry,
  read_set, hit_count, approved hashes); cache.db holds derived indexes + `last_indexed_op_id`;
  WAL pragma at open; schema created at init (design D6).
  Done when: opening a fresh repo creates both files; `PRAGMA journal_mode` = `wal` for both;
  deleting cache.db leaves every state.db row intact.
  Verify: `cargo test state_store` (negative: a rebuild path that touches state.db rows fails the
  registry-intact assertion).
  Depends on: —; Owner: coder.

- [ ] 3. Daemon lifecycle: socket, PID lock, auto-spawn, shutdown
  Requirement: daemon-core — unix socket, PID lock, auto-spawn, graceful shutdown.
  Scope: `src/daemon/` (new), `src/ipc/` (new), `src/main.rs` (`ward daemon` subcommand).
  Contract: line-delimited JSON IPC per design D2, serving `ping`, `workspace.add`,
  `workspace.list`, `workspace.remove` (D2 method table); `flock` on `.jj/ward/daemon.pid`; client
  auto-spawn with 5s deadline and one retry (design D3); stale socket replaced at startup.
  Done when: `ward daemon` serves a ping; a second instance exits non-zero naming the running PID;
  a client with no daemon auto-spawns and its request succeeds; two concurrent `workspace.add`
  requests both succeed and the jj op log records them one after the other; SIGTERM exits 0.
  Verify: `cargo test daemon_lifecycle` (negative: with the flock call removed, two daemons both
  start and the single-daemon assertion fails; a thread-per-connection handler fails the op-log
  ordering assertion).
  Depends on: 1; Owner: coder.

- [ ] 4. Startup reconciliation
  Requirement: daemon-core — Startup reconciliation of state.db with the op log.
  Scope: `src/daemon/recovery.rs` (new).
  Contract: §6.4 procedure order (lock → read op → reconcile tickets → catch cache up from
  `last_indexed_op_id`); ticket states running/queued/landed; empty queue is a no-op.
  Done when: a seeded `running` ticket whose frozen change is a trunk ancestor becomes `landed`
  with an inbox event; a non-ancestor ticket returns to `queued`; kill -9 mid-mutation leaves no
  stranded `running` ticket after restart.
  Verify: `cargo test recovery` (negative: skipping the reconcile step leaves the stranded-ticket
  assertion failing).
  Depends on: 2, 3; Owner: coder.

- [ ] 5. `ward init`
  Requirement: repo-init — all four requirements.
  Scope: `src/cli/init.rs` (new), `src/main.rs`.
  Contract: fresh dir → colocated repo; existing git repo → colocated enabled, history kept;
  `.jj`-only dir → non-zero, no changes; config.toml created once with the #2 sample keys; trunk
  bookmark created once, never moved; daemon started (design D7).
  Done when: init in a temp dir yields `.git`, `.jj`, `.ward/config.toml`, trunk bookmark, a
  reachable daemon, and `state.db` + `cache.db` exist with the schema applied (init calls the task
  2 schema bootstrap); re-run is a no-op preserving the config byte-for-byte.
  Verify: `cargo test init_flow` (negative: `.jj`-only directory exits non-zero and creates
  nothing).
  Depends on: 1, 2, 3; Owner: coder.

- [ ] 6. `ward workspace new|list|remove`
  Requirement: workspace-registry — all three requirements.
  Scope: `src/cli/workspace.rs` (new), `src/workspace/registry.rs` (new).
  Contract: path `~/.ward/workspaces/<repo_hash>/<agent>/` (repo_hash per design D5); registry row
  (agent_id, path, base_op_id, bypass=0) written via the daemon `workspace.add` method (D2 table);
  `list` and `remove` are served via the daemon methods `workspace.list`/`workspace.remove` — the
  CLI never calls the engine directly; base_op_id from op_head at creation; duplicate agent and
  unknown agent exit non-zero; externally deleted workspace flagged `missing` in list.
  Done when: new/list/remove behave per spec including both error cases.
  Verify: `cargo test workspace_mgmt` (negative: creating the same agent twice leaves exactly one
  registry row and the second command exits non-zero).
  Depends on: 1, 2, 3; Owner: coder.

- [ ] 7. Runbook: README usage + recovery/wipe rules
  Requirement: Closed-Task #8 (docs leave the repo maintainable).
  Scope: `README.md` (new section).
  Contract: documents `ward init`, `ward daemon`, `ward workspace new|list|remove`; states that
  deleting `state.db` loses the queue and that `cache.db` is safe to delete; notes the Linux/macOS
  scope and the socket-path length caveat (design Risks).
  Done when: README covers the commands and both storage rules.
  Verify: `grep -q "state.db" README.md && ./target/debug/ward --help | grep -q workspace`
  (negative: remove the storage note and the grep fails).
  Depends on: 5, 6; Owner: coder.