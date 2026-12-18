---
reviewer: fresh instance, reviewer 2 of 2 (spec-review skill, Closed-Task standard)
reviewed_at: 2026-12-18
verdict: revise
---

# Spec review (recheck) — daemon-core

Mechanical validity: `openspec validate daemon-core --strict` passes (exit 0, run by this reviewer).
Owner Brief is 224 words (<=400 limit OK). Every requirement in all four delta specs carries
happy-path + failure/edge scenarios (repo-init 4, daemon-core 6, state-store 3,
workspace-registry 3). Traceability maps all 16 requirements to tasks 1-7 and back; the block on
#2 is declared at `tasks.md:3-4`.

## Round-1 fix verification (checked against artifacts, not findings.md alone)

| # | Round-1 finding | Status | Evidence |
|---|---|---|---|
| 1 | major — jj-lib version never pinned | **fixed** | `design.md:30-33` names `jj-lib = "0.48"` citing fact #3; `tasks.md:10` repeats the pin. ward-design.md fact #3 (line 747) does cite 0.48. |
| 2 | major — IPC method set unspecified | **fixed** | `design.md:41-48` D2 method table (ping, workspace.add, workspace.list, workspace.remove); `tasks.md:33-34` task 3 serves all four; `tasks.md:71` routes the registry write through `workspace.add`. Residual in finding 3 below. |
| 3 | nit — registry row bypass flag disagreement | **partially fixed** | `tasks.md:71` now writes `bypass=0`; D6 schema has the column (`design.md:62-65`). Residual in finding 2 below. |
| 4 | nit — task 5 Done-when missing state.db/cache.db | **fixed** | `tasks.md:60-62` adds "state.db + cache.db exist with the schema applied (init calls the task 2 schema bootstrap)". |

## New findings

| # | severity | check | finding | evidence | fix |
|---|---|---|---|---|---|
| 1 | major | verification / traceability | The change's central guarantee — serialized single-writer handling — has no acceptance assertion. The daemon-core spec requires it (`specs/daemon-core/spec.md:58-71`: two concurrent mutation requests both land, op log records them one after the other), but no task's Done when asserts concurrency: task 3 asserts only ping, second-instance refusal, auto-spawn, SIGTERM (`tasks.md:36-37`); task 1 asserts a single trait-level workspace add (`tasks.md:12-13`). A cold implementer can ship a daemon that serves requests concurrently (e.g. a thread per connection) and pass every Done when — the exact wrong behavior Q16 rules out. | `specs/daemon-core/spec.md:63-71` vs `tasks.md:36-37` | Add to task 3's Done when: "two concurrent workspace.add requests both succeed and the jj op log records them in order", and assert it in `cargo test daemon_lifecycle`. |
| 2 | nit | consistency | Registry row vocabulary still disagrees in three places: D6 DDL uses `agent`/`repo_root` (`design.md:62-63`), state-store spec lists (agent_id, path, base_op_id, bypass flag) (`specs/state-store/spec.md:13-14`), workspace-registry spec lists (agent_id, path, base_op_id) with no bypass (`specs/workspace-registry/spec.md:14-15`). Leftover of round-1 nit 3. | `design.md:62` vs `specs/workspace-registry/spec.md:14` | Pick one column vocabulary (D6 is the DDL authority) and add the bypass column/default note to the workspace-registry requirement text. |
| 3 | nit | cold-implementer | Task 6 names only the `workspace.add` daemon route (`tasks.md:70-72`); it never states that `workspace list`/`remove` go through the daemon either. `workspace.remove` is a mutation (jj workspace forget), so per D2/task 3 it must go through the serialized executor; an implementer reading task 6 alone could call the engine directly. | `tasks.md:67-77` vs `design.md:41-51` | One clause in task 6's Contract: list and remove are served via the daemon methods in the D2 table. |
| 4 | nit | consistency | Proposal cites a non-existent cargo feature name `bundled-sqlite` (`proposal.md:49`); rusqlite's feature is `bundled`, as design D4 correctly states (`design.md:55-56`). | `proposal.md:49` vs `design.md:55` | Align the proposal wording to `bundled` (design is authoritative). |

Verdict: **revise** — finding 1 is a missing acceptance guard on the single-writer guarantee the
change exists for (Q16); the fix is one Done-when line plus its test assertion. Findings 2-4 are
local. Round-1 majors 1 and 2 are verified fixed; no blockers. Approve once finding 1 lands.