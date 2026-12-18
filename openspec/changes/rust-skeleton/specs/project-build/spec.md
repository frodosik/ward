# Delta spec — project-build

## ADDED Requirements

### Requirement: The repository builds and gates itself

The ward repository SHALL build with `cargo build` and be gated in CI by fmt, clippy `-D warnings`,
and test; a red gate blocks the push from merging.

#### Scenario: Clean tree passes the gate

- **WHEN** a push contains a tree where fmt, clippy and test all pass
- **THEN** the CI run is green and the change is mergeable

#### Scenario: Lint violation fails the gate

- **WHEN** a push contains a clippy violation (`-D warnings`)
- **THEN** the CI run is red and the merge is blocked
