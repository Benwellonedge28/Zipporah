# Memory command adapter

**ZIP-CLI-COMMANDS-MEMORY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/memory.rs`

## Required implementation behavior

Search scoped records, export only to an approved destination, and require explicit owner permission for purge. Return durable receipt and visibility status.

## Decision and failure order

Authorize workspace and scope before exposing hit counts or destination existence. Bind export to an approved destination handle. Purge requires current owner authority and a receipt. Separate logical removal from completion of physical cleanup.

## Acceptance

**ZIP-CLI-COMMANDS-MEMORY-T01.** Cross-workspace query reveals no private memory data.

Probe a denied workspace with one hit and zero hits. Both must return the same denial. Revoke export authority before publication and verify no published bytes.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `memory` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
