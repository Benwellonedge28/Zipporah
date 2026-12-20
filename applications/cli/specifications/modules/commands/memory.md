# Memory command adapter

**ZIP-CLI-COMMANDS-MEMORY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/memory.rs`

## Required implementation behavior

Search scoped records, export only to an approved destination, and require explicit owner permission for purge. Return durable receipt and visibility status.

## Decision and failure order

Authorize workspace and scope before exposing hit counts or destination existence. Bind export to an approved destination handle. Purge requires current owner authority and a receipt. Separate logical removal from completion of physical cleanup.

## Typed adapter contract

Use `Search(query, scope), Export(scope, output), Purge(scope)` from the [gateway contract](../../../specifications/gateway.md). Use Read, Create and Change(n) respectively. Keep query and hit count outside denied records. Compare the publication epoch again before making an export visible. A purge receipt acknowledges logical removal only until the cleanup service supplies completion evidence.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::memory` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-MEMORY-T01.** Cross-workspace query reveals no private memory data.

Probe a denied workspace with one hit and zero hits. Both must return the same denial. Revoke export authority before publication and verify no published bytes.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `memory` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
