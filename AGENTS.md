# Ward — agent instructions

Read the central knowledge project card before planning:

- local: `~/git/llm-stack/knowledge/projects/ward/project.md`
- Forgejo mirror: `http://100.99.144.101:3000/frodosik/knowledge/src/branch/main/projects/ward/project.md`

Start at `~/git/llm-stack/knowledge/map.md` and load only the active project's KB.

## Work items

- Work items live in Forgejo `frodosik/ward`; there is no local board.
- Use the native issue templates in `.forgejo/ISSUE_TEMPLATE/` (`Idea`, `Triaged work item`,
  `Spec`, `Review`). Do not recreate them from memory.
- The canonical labels, queue rules, project card and migration report are in the central knowledge
  repo; do not copy or fork them here.

## Active change

`openspec/changes/rust-skeleton/` is the active Track B change; issue `#2` links it. The
`change:rust-skeleton` label stays unset until the change is reviewed.

## Boundaries

- Design authority: `docs/ward-design.md` (Ukrainian). Planning artifacts: `openspec/`.
- Do not push, merge, release or deploy without the owner. Agents propose; the owner approves.
