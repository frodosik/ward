# Spec Delta

## Purpose

`ward init` brings a repository under ward control: it verifies or creates a colocated jj repo,
creates `.ward/config.toml`, creates the `trunk` bookmark and starts the daemon.

## ADDED Requirements

### Requirement: Init verifies or creates a colocated jj repository

`ward init` SHALL verify that the target directory is a colocated jj repository (`.git` and `.jj`
present). If neither exists, it SHALL create a colocated repo; if a git repo exists without `.jj`,
it SHALL enable colocated mode without losing history. (Issue #3; design §6.2 step 1.)

#### Scenario: Fresh directory

- **WHEN** `ward init` runs in an empty directory
- **THEN** `.git` and `.jj` exist afterwards and the command exits 0

#### Scenario: Existing git repository

- **WHEN** `ward init` runs inside an existing git repository with commits
- **THEN** colocated mode is enabled and every previous commit remains reachable

#### Scenario: Non-colocated jj repository

- **WHEN** `.jj` exists without `.git`
- **THEN** init exits non-zero with an actionable message and changes nothing

### Requirement: Init creates .ward/config.toml without overwriting

When init runs and `.ward/config.toml` is absent, it SHALL be created with the sample-schema keys
from issue #2 (`gate.command`, `tree_sitter.language`, `sandbox.allowlist`); an existing file MUST
NOT be overwritten.

#### Scenario: Config created on first init

- **WHEN** init runs in a repository without `.ward/config.toml`
- **THEN** the file exists and parses as TOML with the three sample keys

#### Scenario: Existing config preserved

- **WHEN** init runs in a repository that already has `.ward/config.toml`
- **THEN** the file is unchanged byte-for-byte

### Requirement: Init creates the trunk bookmark

When init runs and the `trunk` bookmark is absent, it SHALL be created at the current jj change;
an existing trunk bookmark MUST NOT be moved. (Design §2 term Trunk; §6.2 step 1.)

#### Scenario: Bookmark created

- **WHEN** init runs in a repository without the `trunk` bookmark
- **THEN** `jj` lists a `trunk` bookmark at the current change

#### Scenario: Re-init does not move trunk

- **WHEN** init runs twice in the same repository
- **THEN** the trunk bookmark points at the same change after the second run

### Requirement: Init starts the daemon

When init completes successfully, the daemon SHALL be running: `.jj/ward/daemon.sock` accepts
connections and `.jj/ward/daemon.pid` holds a live PID. If a daemon is already running, init SHALL
report it and MUST NOT spawn a second one.

#### Scenario: Daemon reachable after init

- **WHEN** init completes
- **THEN** a ping over `.jj/ward/daemon.sock` round-trips and the PID in `daemon.pid` is alive

#### Scenario: Init while daemon already running

- **WHEN** init runs while a daemon is already running
- **THEN** init reports the running daemon and exactly one daemon process exists afterwards