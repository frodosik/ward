# Spec Delta

## Purpose

The daemon is ward's single serialized writer to jj: it owns the unix socket and the PID lock,
serializes every mutation, auto-spawns for clients, and reconciles `state.db` against the jj op
log at startup (issue #3; design Q16, §6.4).

## ADDED Requirements

### Requirement: Daemon listens on a unix socket

The daemon SHALL listen on `<repo>/.jj/ward/daemon.sock` and serve line-delimited JSON requests. A
stale socket left by a dead daemon MUST be replaced at startup.

#### Scenario: Socket serves requests

- **WHEN** the daemon is running
- **THEN** `.jj/ward/daemon.sock` exists and a ping request round-trips

#### Scenario: Stale socket from a crashed daemon

- **WHEN** the daemon starts and the socket file exists but no process holds it
- **THEN** startup replaces the stale socket and the ping round-trips

### Requirement: PID lock allows exactly one daemon

The daemon SHALL hold an exclusive `flock` on `.jj/ward/daemon.pid` for its lifetime; a second
start while the lock is held MUST fail fast with a non-zero exit and a message naming the running
PID.

#### Scenario: Second daemon refused

- **WHEN** a second `ward daemon` starts while the first holds the lock
- **THEN** the second exits non-zero naming the running PID and the first keeps serving

#### Scenario: Lock released after crash

- **WHEN** the daemon is killed with SIGKILL and a new `ward daemon` starts
- **THEN** the new daemon starts successfully because the OS released the flock

### Requirement: Clients auto-spawn a missing daemon

A ward client that needs the daemon SHALL check the lock, spawn `ward daemon` in the background
when no live daemon holds it, wait for the socket with a bounded deadline, then send the request;
a spawn failure SHALL be reported, never hang.

#### Scenario: First client spawns the daemon

- **WHEN** a client command runs with no daemon alive
- **THEN** the daemon is spawned, the socket becomes reachable, and the request succeeds

#### Scenario: Spawn failure is reported

- **WHEN** the client cannot spawn the daemon within the deadline
- **THEN** the client exits non-zero with an error message and does not hang

### Requirement: All jj mutations are serialized

Ward SHALL perform every jj mutation through one serialized executor inside the daemon; concurrent
client requests are handled one at a time so the jj op log stays consistent. (Q16; fact #10.)

#### Scenario: Concurrent mutations both land in order

- **WHEN** two mutation requests arrive concurrently
- **THEN** both succeed and the jj op log records them one after the other

#### Scenario: Slow request blocks the next, no interleaving

- **WHEN** a slow mutation is in flight and a second request arrives
- **THEN** the second waits for the first and no interleaved jj write occurs

### Requirement: Startup reconciliation of state.db with the op log

At startup the daemon SHALL: take the PID lock; read the current jj op; for every `state.db`
ticket in `running` or `queued`, mark it `landed` (with an inbox event) when its frozen change or a
rebased descendant is an ancestor of trunk, otherwise return it to `queued`; then bring `cache.db`
up to date from `last_indexed_op_id`. (Design §6.4 startup procedure.)

#### Scenario: Landed ticket reconciled

- **WHEN** the daemon restarts with a `running` ticket whose frozen change is a trunk ancestor
- **THEN** the ticket is `landed` and its author has an inbox event

#### Scenario: Stranded ticket returns to queue

- **WHEN** the daemon restarts with a `running` ticket whose frozen change is not a trunk ancestor
- **THEN** the ticket is back to `queued`

#### Scenario: Kill during a mutation

- **WHEN** the daemon is killed with SIGKILL mid-mutation and restarted
- **THEN** no ticket is left stranded in `running`

### Requirement: Graceful shutdown

On SIGTERM or SIGINT the daemon SHALL close the socket, release the lock and exit 0.

#### Scenario: SIGTERM stops cleanly

- **WHEN** the running daemon receives SIGTERM
- **THEN** it exits 0 and the socket no longer accepts connections

#### Scenario: SIGKILL leaves the lock free

- **WHEN** the daemon is killed with SIGKILL
- **THEN** the PID file remains but the flock is free and the next client auto-spawn succeeds