---
reviewer: fresh instance (spec-review skill, Closed-Task standard)
reviewed_at: 2026-12-19
verdict: approve
---

# Spec review — daemon-core

Mechanical validity: `openspec validate daemon-core --strict` passes (per task context; not re-run by this reviewer). Owner Brief is ~230 words (<=400 limit OK). All requirements carry happy-path + failure/edge scenarios. Traceability is complete in both directions (repo-init 4/4, daemon-core 6/6, state-store 3/3, workspace-registry 3/3 requirements mapped to tasks 1-6).

| # | severity | check | finding | evidence | fix |
|---|---|---|---|---|---|
| 1 | major | explicit contract | The exact jj-lib pin is never named. Task 1 and design D1 both require an "exact pin", but no version value exists in any artifact (design.md:30-35, tasks.md:6-15). A cold implementer must invent the dependency pin — a material decision, since jj-lib is 0.x with API churn (design's own risk row, design.md:59). | `design.md:30`, `tasks.md:8` | Name the pinned jj-lib version in design D1 (fact #3 of ward-design.md cites 0.48) and repeat it in task 1's Contract line. |
| 2 | major | cold-implementer / contract | The IPC method set is unspecified. Design D2 (design.md:36-39) defines the JSON envelope only; no task defines which methods the daemon serves in this change. The serialized-writer scenarios (daemon-core spec:58-71) require "two mutation requests", and ward-design §6.2 step 2 says the daemon performs `jj workspace add`, yet task 6 (tasks.md:64-73) never states whether `ward workspace new|list|remove` goes through the daemon socket or calls the engine directly. This is a material ambiguity for tasks 3 and 6. | `design.md:36`, `tasks.md:64-73`, `specs/daemon-core/spec.md:58` | Add the method list this change must serve (at minimum: ping plus the mutation methods the executor exposes, and the workspace add/list/remove path) to design D2; point tasks 3 and 6 at it. |
| 3 | nit | consistency | Registry row fields disagree: state-store spec includes the "bypass flag" column (specs/state-store/spec.md:13-14, per ward-design §6.4 registry row), while workspace-registry spec and task 6 list only (agent_id, path, base_op_id) (specs/workspace-registry/spec.md:13-15, tasks.md:67). | `specs/state-store/spec.md:14` vs `tasks.md:67` | Align the registry schema listing: either include the bypass flag in workspace-registry/task 6 or state that task 6 only writes the first three columns. |
| 4 | nit | traceability | state-store scenario "Operational data written at init" asserts state.db exists after init, but task 5's Done when (tasks.md:58-59) lists only .git/.jj/config.toml/trunk/daemon; task 2's "opening a fresh repo creates both files" never names which entry point init uses. | `tasks.md:52-62`, `specs/state-store/spec.md:22-25` | Add "state.db and cache.db created with schema" to task 5's Done when, or state in task 2 that the init path calls the schema bootstrap. |

Verdict: **revise** — findings 1 and 2 are material (unresolved dependency pin; unspecified IPC mutation surface affecting tasks 3 and 6). Fix both in design.md/tasks.md; the nits are local. No blocker: nothing implements wrong behavior as written, and the change's scope, non-goals, traceability and scenario coverage meet the Closed-Task standard.

## Round-2 disposition (2026-12-18)

Recheck council (2 fresh reviewers, `findings-recheck-2.md`): verdict revise — 1 major + 3 nits.
All four fixed in artifacts:

- Major (no concurrency acceptance assertion): task 3 Done-when + Verify now assert two concurrent
  `workspace.add` requests serialize in the op log (thread-per-connection handler fails).
- Nit (registry vocabulary split): D6 DDL aligned to `agent_id`/`path`; bypass added to the
  workspace-registry requirement text.
- Nit (task 6 silent on list/remove route): contract now states list/remove are served via the
  daemon D2 methods; CLI never calls the engine directly.
- Nit (`bundled-sqlite` typo): proposal aligned to rusqlite's `bundled` feature.

## Round-3 recheck (2026-12-19)

Fresh instance, re-verifying every prior disposition against the artifacts (not the disposition
text), then the full Closed-Task eight tests fresh. Mechanical validity:
`openspec validate daemon-core --strict` — "Change 'daemon-core' is valid", exit 0 (run by this
reviewer). Traceability re-checked both ways: repo-init 4/4 → task 5, daemon-core 6/6 → tasks
3-4, state-store 3/3 → task 2, workspace-registry 3/3 → task 6; task 7 = Closed-Task #8 docs.
Owner Brief within limit. Design D1's fact #3 claim checked against docs/ward-design.md:747 —
0.48 is cited there.

### Prior-item recheck

| Round | Item | Status | Evidence |
|---|---|---|---|
| R1-1 | major — jj-lib pin never named | **fixed** | `design.md:32` names `jj-lib = "0.48"` citing fact #3; `tasks.md:10` repeats the pin; `docs/ward-design.md:747` (fact #3) does cite 0.48. |
| R1-2 | major — IPC method set unspecified | **fixed** | `design.md:41-48` D2 table (ping, workspace.add, workspace.list, workspace.remove); `tasks.md:33-34` task 3 serves all four; `tasks.md:72-75` task 6 routes registry writes and list/remove through the daemon. |
| R1-3 | nit — registry bypass column disagreement | **fixed** | `design.md:62-63` D6 DDL `workspaces(agent_id TEXT PK, path TEXT, base_op_id TEXT, bypass INTEGER NOT NULL DEFAULT 0)`; `specs/state-store/spec.md:14` and `specs/workspace-registry/spec.md:14-15` both list the bypass flag (default 0); `tasks.md:73` writes `bypass=0`. |
| R1-4 | nit — task 5 Done-when missing state.db/cache.db | **fixed** | `tasks.md:63-64`: "state.db + cache.db exist with the schema applied (init calls the task 2 schema bootstrap)". |
| R2-1 | major — no acceptance assertion for serialized single-writer | **fixed** | `tasks.md:37-38` Done when: "two concurrent workspace.add requests both succeed and the jj op log records them one after the other"; `tasks.md:39-41` Verify negative: a thread-per-connection handler fails the op-log ordering assertion. |
| R2-2 | nit — registry vocabulary split agent/repo_root vs agent_id/path | **fixed** | `design.md:62-63` D6 DDL uses `agent_id`/`path`, matching both specs and `tasks.md:72-73`. |
| R2-3 | nit — task 6 silent on list/remove daemon route | **fixed** | `tasks.md:74-75`: "`list` and `remove` are served via the daemon methods `workspace.list`/`workspace.remove` — the CLI never calls the engine directly". |
| R2-4 | nit — `bundled-sqlite` typo in proposal | **fixed** | `proposal.md:49`: "`rusqlite` with the `bundled` feature", matching design D4 (`design.md:55-56`). |

### New findings (fresh pass)

| # | severity | check | finding | evidence | fix |
|---|---|---|---|---|---|
| 1 | nit | hidden decisions / traceability | Task 5 cites "design D7" for daemon start, but D7 is the trunk-bookmark decision (`design.md:66-67`); no design decision covers init's daemon start, and the repo-init scenario "Init while daemon already running" (`specs/repo-init/spec.md:73-76`) has no assertion in task 5's Done when/Verify. | `tasks.md:61` vs `design.md:66` | Point the daemon-start clause at the daemon-core auto-spawn decision (D3) or drop the cite; add "if a daemon is running, init reports it and spawns nothing" to task 5's Done when. |
| 2 | nit | verification | State-store scenario "Rebuild after deletion" (`specs/state-store/spec.md:33-36`) has no Done-when assertion: task 2 asserts rows intact after deletion (`tasks.md:25-26`) and task 4's Contract names the cache catch-up (`tasks.md:47-48`), but no task asserts the indexes are actually rebuilt. | `tasks.md:24-27,47-48` vs `specs/state-store/spec.md:33-36` | Add to task 4's Done when: after deleting cache.db and restarting, indexes are rebuilt from history. |
| 3 | nit | verification | Daemon-core scenario "Spawn failure is reported" (`specs/daemon-core/spec.md:53-56`) is not asserted: task 3's Done when covers auto-spawn success only (`tasks.md:37`). | `tasks.md:36-38` vs `specs/daemon-core/spec.md:53-56` | Add "a client whose spawn deadline expires exits non-zero without hanging" to task 3's Done when. |

Verdict: **approve** — all four round-1 items and all four round-2 items verified fixed against the
artifacts; no blocker or major in the fresh pass. The three new findings are local acceptance-assertion
gaps on secondary scenarios and do not block implementation.
