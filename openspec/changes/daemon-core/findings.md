---
reviewer: fresh instance (spec-review skill, Closed-Task standard)
reviewed_at: 2026-12-18
verdict: revise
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
