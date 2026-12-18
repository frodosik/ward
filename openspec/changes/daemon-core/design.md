# Design

## Context

Issue #2 lands the crate `wardvcs`, binary `ward` and the CI gate; nothing else exists yet. The
design authority is `docs/ward-design.md` (Ukrainian): §6.1 components, §6.2 steps 1-2 (init and
workspace flows), §6.4 storage layout and startup procedure, Q16 (daemon = single writer), Q21
(three storage layers). Constraints that shape this design: jj-lib is 0.x behind an adapter trait
(Q1); agent workspaces must live outside the repo tree (fact #11); the git backend is "not
entirely lock-free", hence the single writer (fact #10). See proposal.md — Why for motivation.

## Goals / Non-Goals

**Goals:**

- Daemon lifecycle that later components (#4 CLI, #5 shims, #6 checkpoint, #7 queue) can rely on:
  socket, PID lock, auto-spawn, serialized writer executor.
- The Q21 storage split with a schema that #7 (tickets) and #9 (inbox/cursors) can extend without
  migration churn.
- Crash recovery exactly as §6.4 prescribes, testable with kill -9.
- An IPC contract stable enough that #4/#5 are thin socket clients.

**Non-Goals:**

- Queue worker, gate runner, ward engine, event-bus delivery, sandbox, shims (issues #7, #8, #9,
  #5); indexer content beyond the cache.db schema; lease/claim (v0.2).

## Decisions

- **D1 — jj access via a pinned adapter trait.** `WorkspaceEngine` trait (create_workspace,
  list_workspaces, op_head, snapshot, per Q1's method list) implemented over an exact-pinned
  jj-lib version — `jj-lib = "0.48"` (the version cited in ward-design.md fact #3; cargo resolves
  the patch at build time, the minor is not bumped without a separate task); version bumps are a
  separate task. Alternative considered: shell out to the `jj` CLI directly — rejected as the
  primary path because Q1 mandates the adapter, but the trait makes a CLI-backed implementation a
  drop-in if the 0.x API blocks a method. Only methods this change needs are implemented now.
- **D2 — IPC: line-delimited JSON over the unix socket.** Request `{id, method, params}`, response
  `{id, ok, result | error}`, one request per line, `version` field for future evolution. Rationale:
  the product idiom is already `--json` (§6.8); 3-8 local clients need no binary protocol.
  Alternatives: gRPC (heavy dependency), custom binary framing (no payoff at this scale).
  Methods this change serves (the serialized executor owns every mutation):

  | Method | Params | Result |
  |---|---|---|
  | `ping` | — | `{}` |
  | `workspace.add` | `{agent, path}` | `{agent, path, base_op_id}` |
  | `workspace.list` | — | `[{agent, path, base_op_id, bypass}]` |
  | `workspace.remove` | `{agent}` | `{}` |

  Later changes extend the table (`checkpoint`, `integrate` in #6/#7); the executor serializes all
  of them the same way.
- **D3 — PID lock via `flock(LOCK_EX|LOCK_NB)` on `.jj/ward/daemon.pid`;** the file stores the PID
  for diagnostics only. Client auto-spawn: detached `ward daemon`, socket-readiness deadline of 5
  seconds, one retry, then a hard error. Deadlines are local technique, not contract.
- **D4 — SQLite via `rusqlite` with the `bundled` feature** (no system SQLite dependency; identical
  builds on Linux and macOS CI). WAL pragma set at open; the serialized executor owns the only
  write connection.
- **D5 — `repo_hash` = first 12 hex chars of SHA-256 of the canonicalized absolute repo path.**
  Stable per machine, collision-safe for one developer's workspaces. The design doc leaves the
  hash unspecified; this is a non-material local choice.
- **D6 — state.db schema is created at init** with the tables §6.4 assigns to state.db (tickets,
  inbox, cursors, workspace registry `workspaces(agent TEXT PK, repo_root TEXT, base_op_id TEXT,
  bypass INTEGER NOT NULL DEFAULT 0)`, read-set, hit_count, approved hashes), even though #7/#9
  fill them later; recovery reads tickets defensively (empty queue = no-op). The `bypass` flag
  marks workspaces created outside ward (default 0; set by future bypass detection).
- **D7 — trunk bookmark name is `trunk`** (§2 term Trunk); init creates it at the current change
  if absent and never moves it.
- **D8 — platform: Linux and macOS only** (unix socket, bubblewrap/seatbelt era). Forgejo CI runs
  Linux; macOS is covered by the runbook and local runs, not CI in this change.

## Risks / Trade-offs

- jj-lib 0.x API churn breaks the build → exact pin + adapter trait; updates are a separate task
  (Q1 risk row).
- Daemon is a single point of failure → PID lock + client auto-spawn + §6.4 reconciliation; the
  kill -9 test is the evidence (design §9.1 risk rows).
- state.db corruption has no defined recovery in the design doc → out of scope here; mitigation is
  WAL + never-erase + a runbook warning that deleting state.db loses the queue. If corruption is
  observed in practice, a recovery procedure becomes its own work item.
- Very long repo paths can exceed the unix socket path limit (~108 chars) → `.jj/ward/daemon.sock`
  is short relative to the repo root; documented in the runbook.
- Bundled SQLite increases compile time → accepted; CI keeps the full-suite budget in mind.

## Migration Plan

None: new code and new runtime state only. Rollback = revert the merge commit; dev-time state
under `<repo>/.jj/ward/` and `~/.ward/workspaces/` is disposable.