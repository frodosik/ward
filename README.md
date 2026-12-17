# ward

Local coordination layer for parallel AI coding agents on one repository, built on [Jujutsu](https://github.com/jj-vcs/jj).

- **Wards:** executable invariants with a human-written *why*. The gate blocks changes that violate them; agents may only propose candidates, humans approve.
- **Drift:** an agent learns who changed the files it is working on, when, and why.
- **Single writer + queue:** a daemon is the only writer to jj; changes land on a local trunk one by one through a gate (full test suite + hard wards) in a sandbox.
- **Harness-agnostic:** works with any agent that runs shell commands. Events arrive as `[ward]` lines on stderr of `ward`, `git`, and `jj`. Hooks and MCP are optional adapters.
- **Humans push.** Agents have no push credentials.

Status: design. Nothing is implemented yet.

- Design: [docs/ward-design.md](docs/ward-design.md) (Ukrainian)
- Agent skill: [skills/ward/SKILL.md](skills/ward/SKILL.md)

```text
[ward] drift: src/auth.rs
by: agent-2 (change kzvqpxlw, op #142, 1m ago)
why: token TTL 15m per security audit
next: ward diff kzvqpxlw | ward sync
```
