# Spec Delta

## Purpose

Ward's local storage is split into an operational `state.db` (never erased) and a derived
`cache.db` (erasable, rebuildable), both under `.jj/ward/` in SQLite WAL mode. (Issue #3; design
Q21, §6.4.)

## ADDED Requirements

### Requirement: state.db holds operational state and is never erased

`.jj/ward/state.db` SHALL hold the integration tickets, the agent inbox and delivery cursors, the
workspace registry (agent_id, path, base_op_id, bypass flag), the read-set, candidate `hit_count`
and approved extended-rights hashes; ward MUST NOT treat this file as disposable cache.

#### Scenario: Registry row survives cache wipe

- **WHEN** a workspace is registered and `cache.db` is deleted
- **THEN** every state.db row (registry, cursors, tickets) is intact

#### Scenario: Operational data written at init

- **WHEN** init completes
- **THEN** state.db exists with the schema tables and WAL mode enabled

### Requirement: cache.db is derived and rebuildable

`.jj/ward/cache.db` SHALL hold only derived indexes (trailers to Change ID with
`last_indexed_op_id`, symbol index); deleting it MUST NOT lose operational data and the daemon
SHALL rebuild it from jj/git history and `.ward/`.

#### Scenario: Rebuild after deletion

- **WHEN** cache.db is deleted and the daemon restarts
- **THEN** the indexes are rebuilt and no operational state was lost

#### Scenario: Rebuild on a repo with no indexed ops

- **WHEN** the daemon rebuilds cache.db for a repository with no indexed operations yet
- **THEN** the rebuild exits 0 with empty indexes

### Requirement: Databases open in WAL mode

Both `state.db` and `cache.db` SHALL be opened in SQLite WAL journal mode.

#### Scenario: WAL confirmed for both files

- **WHEN** either database is opened
- **THEN** `PRAGMA journal_mode` returns `wal`

#### Scenario: Committed rows survive an unclean kill

- **WHEN** a committed write is followed by SIGKILL and the database is reopened
- **THEN** the committed row is present and the journal mode is still `wal`