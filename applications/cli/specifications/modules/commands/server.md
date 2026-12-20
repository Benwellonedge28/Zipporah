# Server command adapter

**ZIP-CLI-COMMANDS-SERVER-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/server.rs`

## Required implementation behavior

Start through runtime or approved service supervisor, verify loopback and profile, and stop by owned service ID. Requesting remote binding is a separate scope.

## Decision and failure order

Resolve an owned service identity and generation through the supervisor. Compare both before stopping. A recycled PID is insufficient. Validate actual listener addresses before reporting startup success and close any unauthorized listener.

## Acceptance

**ZIP-CLI-COMMANDS-SERVER-T01.** Default startup creates no remote listener; stale service identity cannot terminate unrelated process.

Replace the supervised instance while retaining its PID. A stop for the old identity returns conflict and leaves the replacement running.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `server` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
