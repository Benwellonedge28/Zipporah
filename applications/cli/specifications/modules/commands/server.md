# Server command adapter

**ZIP-CLI-COMMANDS-SERVER-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/server.rs`

## Required implementation behavior

Start through runtime or approved service supervisor, verify loopback and profile, and stop by owned service ID. Requesting remote binding is a separate scope.

## Decision and failure order

Resolve an owned service identity and generation through the supervisor. Compare both before stopping. A recycled PID is insufficient. Validate actual listener addresses before reporting startup success and close any unauthorized listener.

## Typed adapter contract

Use `Start, Stop` from the [gateway contract](../../../specifications/gateway.md). Use Create and Change(n) respectively. The supervisor binds workspace, instance and generation to the receipt. A replaced instance yields Conflict even when its process number matches. The reference simulates a loopback address and a generation change without opening a listener.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::server` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-SERVER-T01.** Default startup creates no remote listener; stale service identity cannot terminate unrelated process.

Replace the supervised instance while retaining its PID. A stop for the old identity returns conflict and leaves the replacement running.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `server` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
