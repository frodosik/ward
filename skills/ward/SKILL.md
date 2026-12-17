---
name: ward
description: Coordination protocol for parallel coding agents on one repo via ward. Use when your workspace was started by `ward run`, when command output contains lines starting with `[ward]`, or when a `.ward/` directory exists. Covers the work loop (status, commit/checkpoint, integrate), reading `[ward]` events (landed, rejected, drift, blocked, scope-removed, context, reverted) and the required response to each, allowed git commands, proposing wards, and hard prohibitions.
---

# ward

ward coordinates multiple agents on one repo (on top of Jujutsu). Each agent has its own workspace; a daemon is the only writer to jj; changes land on local trunk through a serialized queue whose gate runs the full test suite and all hard wards (executable invariants, each with a human-written "why"). Humans approve candidate wards and do all pushes.

**Invariant to protect: trunk stays green; wards are never silently weakened.**

## Loop

1. `ward status` at task start.
2. Work in your workspace (your cwd).
3. Save progress: `git commit -m "<why>"` or `ward checkpoint --intent "<why>"`. Intent = **why**, not what.
4. `ward integrate` — returns a ticket. The result arrives later as a `[ward]` event.
5. Keep working. Events are appended to the stderr of every `ward`, `git` and `jj` command you run.

## Events

Format (stderr; with `--json`, in `"events": []`):

```
[ward] <event>: <subject>
violated: ...
by: agent-2 (change kzvqpxlw, op #142, 1m ago)
at: path#symbol | path:line
why: ...
next: ...
```

Keys in order: `violated, by, at, why, next`. At most 3 events per delivery; overflow line `[ward] +N more: ward events`.

**Always act on `next:`.** Never ignore an event.

| Event | Meaning | You must |
|---|---|---|
| `landed` | Your change passed the gate and is on trunk. | Continue. Start the next task with `ward sync`. |
| `rejected` | Gate failed (tests or a hard ward). | Read `violated`/`at`/`why`. Fix **your code**, checkpoint, `ward integrate` again. |
| `drift` | Trunk changed files you touched or inspected after your horizon. | Between tasks: `ward sync`. Mid-task: `ward diff <change>`, then `ward ack <change> --reason "<why my change is compatible>"`. |
| `blocked` | Your integration is held up. | Follow `next:`; work on something else meanwhile. |
| `scope-removed` | A change removes or moves a ward's scope; goes to a human gate. | Expected. Work on something else. |
| `context` | Hard/candidate wards cover a path you changed for the first time in this change. | `ward show <id>`; keep your change within the ward's `why`. |
| `reverted` | (v0.2) A landed change was reverted. | Follow `next:`; `ward diff <change>` to see what. |

`rejected`:
- Fix the code under test. Never edit, loosen, or delete the ward's check or its test.
- If the contract truly changed, propose a replacement with `ward propose` (see Wards); a human decides.

`drift`:
- An ack reason states concrete compatibility, not "ok".
- If you cannot justify an ack, `ward sync` and re-verify.

## Git

`git` and `jj` are shimmed. Their output is authoritative; trust it. `jj` follows the same rules: reads work, mutations are refused.

| Command | Behaviour |
|---|---|
| `git status`, `diff`, `log`, `blame`, `show`, `describe` | Work. Files you inspect (`diff -- p`, `log -- p`, `blame p`, `show :p`) count toward drift detection. |
| `git commit -m "<why>"`, `git commit -am "<why>"` | Translated to `ward checkpoint`; output says so. Message = why. |
| `--amend`, `add -p`, `stash`, `checkout`, `switch`, `rebase`, `merge`, `reset`, `push` | Refused with a one-line hint. Follow the hint. Do not retry, rephrase, or call git by absolute path. |

Need fresh trunk: `ward sync`.

- Stay inside your workspace: do not `cd` or run commands outside it; mutations from outside are refused.
- Run `git status` as its own command, not at the end of a long pipeline: events are printed at the end of output.
- Unresolved events repeat until you resolve them (`ward sync`, `ward ack`, a new `ward integrate`).

## Wards

| Kind | Meaning |
|---|---|
| hard | Executable invariant + human-written why. Enforced by the gate. You cannot change it. |
| candidate | Proposed, awaiting human approval. Heed its `why`. |
| soft | Advisory; surfaces as context, does not gate. |

Run `ward propose <ward-id> --scope <path#symbol> --why "<reason>" --check "<command>"` only when all hold:
- You fixed a non-obvious bug, race, limit, or external contract that existing tests did not catch.
- At most one candidate per task.
- The check is fast and deterministic.

`ward propose` writes the candidate file in `.ward/wards/` and runs the check once in the sandbox; a human approves. Never edit `.ward/wards/` by hand.

Changes that remove or move a ward's scope go to a human gate (`scope-removed`). Expected; keep working on something else.

## Prohibitions

- No push of any kind; humans push.
- No history rewriting (`jj` mutations are refused like git ones).
- No editing wards or their checks/tests to make the gate pass.
- No network or secret access from tests.
- No bypassing the shim (absolute-path git/jj, altered PATH).

## Commands

| Command | Purpose |
|---|---|
| `ward status` | Workspace state; run at task start. |
| `ward checkpoint --intent "<why>"` | Record work as a change with its why (same as `git commit -m`). |
| `ward integrate` | Queue your change for the gate; returns a ticket, result arrives as event. |
| `ward sync` | Move workspace onto fresh trunk; only between tasks or after drift. |
| `ward diff <change>` | Show what a change did. |
| `ward ack <change> --reason "<why compatible>"` | Acknowledge drift; records a `Ward-Ack` trailer. |
| `ward show <id>` | Show a ward. |
| `ward events` | Print pending events. |
| `ward propose <id> --scope <path#symbol> --why "<reason>" --check "<cmd>"` | Create a candidate ward for human approval. |

`--json` on a `ward` command puts events in an `events: []` array instead of stderr.

Human-only: `ward review`, `ward approve`, `ward run`, `ward env`, push.
