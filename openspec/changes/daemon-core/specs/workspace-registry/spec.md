# Spec Delta

## Purpose

Agent workspaces are jj workspaces outside the repository tree, registered in `state.db` with
their horizon `base_op_id`; `ward workspace new|list|remove <agent>` manages them. (Issue #3;
design §6.2 step 2, fact #11.)

## ADDED Requirements

### Requirement: workspace new creates a registered workspace outside the repo tree

When `ward workspace new <agent>` runs, a jj workspace SHALL be created at
`~/.ward/workspaces/<repo_hash>/<agent>/` (outside the repo tree) and a registry row (agent_id,
path, base_op_id, bypass flag defaulting to 0) SHALL be written to `state.db`.

#### Scenario: Workspace created and registered

- **WHEN** `ward workspace new agent-1` runs in an initialized repository
- **THEN** the directory exists outside the repo, `jj workspace list` shows it, and the registry
  row in state.db holds agent_id, path and base_op_id

#### Scenario: Duplicate agent refused

- **WHEN** `ward workspace new <agent>` runs for an agent that is already registered
- **THEN** the command exits non-zero and no second workspace or registry row is created

### Requirement: workspace list reports registered agents

When `ward workspace list` runs, it SHALL list every registered agent with path and base_op_id,
reconciled against `jj workspace list`.

#### Scenario: Registered agents listed

- **WHEN** two agents were created with `workspace new`
- **THEN** `workspace list` shows both with their paths and horizons

#### Scenario: Externally deleted workspace flagged

- **WHEN** a workspace directory is deleted outside ward and `workspace list` runs
- **THEN** the agent is listed with a missing marker instead of failing the whole list

### Requirement: workspace remove deletes workspace and registry row

When `ward workspace remove <agent>` runs, the jj workspace SHALL be removed and its registry row
deleted from `state.db`.

#### Scenario: Removal is complete

- **WHEN** `ward workspace remove agent-1` runs
- **THEN** the agent is gone from `workspace list` and from `jj workspace list`

#### Scenario: Unknown agent refused

- **WHEN** `ward workspace remove <agent>` runs for an agent that is not registered
- **THEN** the command exits non-zero and nothing is changed