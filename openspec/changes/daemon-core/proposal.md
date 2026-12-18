# daemon-core

## Owner Brief

Ward's single-writer guarantee and crash recovery are the foundation every other v0.1 component
builds on: #4 (agent CLI), #5 (shims), #6 (checkpoint), #7 (queue) all depend on this change
(issue #3). Today the skeleton has no daemon, so agents could write jj in parallel — the exact
pain Q16 rules out — workspaces would sit inside the repo tree (fact #11), and a daemon crash
would leave integration tickets stranded.

This change ships the daemon core: `ward init` (verify/create colocated repo, `.ward/config.toml`,
trunk bookmark, start daemon), the daemon itself (unix socket `.jj/ward/daemon.sock`, PID lock
`.jj/ward/daemon.pid`, single serialized writer), the `state.db`/`cache.db` split (Q21), startup
reconciliation of `state.db` against the jj op log (§6.4), and `ward workspace new|list|remove
<agent>` managing jj workspaces outside the repo tree with `base_op_id` in `state.db`.

Non-goals: the agent command surface (#4), git/jj shims (#5), checkpoint (#6), integration queue
(#7), ward engine and sandbox (#8), drift/event bus (#9), human CLI (#10), hook adapters (#12).
The daemon components queue worker, gate runner, ward engine, event bus and indexer are not built
here; they land with their own issues on top of this core.

Merge danger: Door: two-way (new code and new runtime state only; nothing existing changes
behavior; dev-time state under `.jj/ward/` and `~/.ward/` is disposable). Blast Radius: medium
(first jj-lib and SQLite dependencies enter the crate; state lives outside the repo tree).

## Why

Agents must never write jj directly: mutations need one serialized writer, agent workspaces
outside the repo tree, and crash recovery (issue #3, Q16). Without the daemon core, no other
component can be built or tested safely.

## What Changes

- `ward init`: verify or create a colocated jj repo (`.git` + `.jj`), create `.ward/config.toml`
  from the #2 sample schema, create the trunk bookmark, start the daemon (§6.2 step 1).
- `ward daemon`: unix socket listener at `.jj/ward/daemon.sock`, PID lock at `.jj/ward/daemon.pid`,
  single serialized writer executor over a pinned jj-lib (Q16); clients detect a missing daemon
  via `flock` on the PID file and auto-spawn it in the background (Q16 recovery bullet).
- Storage per Q21/§6.4: `.jj/ward/state.db` (WAL; queue tickets, inbox cursors, workspace
  registry with `base_op_id`, read-set, `hit_count`, approved hashes — never erased) and
  `.jj/ward/cache.db` (derived indexes, erasable, rebuilt from history).
- Startup reconciliation (§6.4 procedure): take PID lock, read current jj op, reconcile
  `running`/`queued` tickets against trunk ancestry (`landed` if the frozen change is a trunk
  ancestor, else back to `queued`), catch `cache.db` up from `last_indexed_op_id`.
- `ward workspace new|list|remove <agent>`: jj workspaces under
  `~/.ward/workspaces/<repo_hash>/<agent>/` (outside the repo tree, fact #11), registry row and
  `base_op_id` written to `state.db` (§6.2 step 2).
- New dependencies: jj-lib (pinned version behind the `WorkspaceEngine` adapter trait, Q1) and a
  bundled SQLite crate (e.g. `rusqlite` with `bundled-sqlite`).

## Capabilities

### New Capabilities

- `repo-init`: `ward init` behavior — repo verification/creation, config, trunk bookmark, daemon start.
- `daemon-core`: daemon lifecycle — unix socket, PID lock, single-writer guarantee, client auto-spawn, graceful shutdown.
- `state-store`: the `state.db`/`cache.db` split — what each holds, erasability, WAL mode, rebuild rules (Q21).
- `workspace-registry`: agent workspace management — `new|list|remove`, jj workspaces outside the repo tree, `base_op_id` registry.

### Modified Capabilities

None — `openspec/specs/` is currently empty; this change introduces the first capabilities.

## Impact

- Code: `Cargo.toml` (jj-lib pinned, SQLite crate), new modules under `src/` (daemon loop, IPC,
  state store, workspace manager, recovery), CLI subcommands `init`, `daemon`, `workspace`.
- Runtime state: `<repo>/.jj/ward/{daemon.sock,daemon.pid,state.db,cache.db}` and
  `~/.ward/workspaces/<repo_hash>/` (new directories outside the repo).
- Platform: Unix socket + bubblewrap-era v0.1 targets Linux and macOS; no Windows support in v0.1.
- Depends on #2 (crate and CI gate must exist first); unblocks #4, #5, #6, #7 (each lists
  "Depends on: #3").