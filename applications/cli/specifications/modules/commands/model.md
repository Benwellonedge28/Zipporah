# Model command adapter

**ZIP-CLI-COMMANDS-MODEL-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/model.rs`

## Required implementation behavior

Translate manifest lookup, import/download, load/unload and benchmark into typed model operations. Network downloads and hardware leases are separately approved.

## Decision and failure order

Separate local import authority from download, activation and device admission. Verify an approved local artifact before registration. A download denial cannot switch providers or trigger a model load.

## Acceptance

**ZIP-CLI-COMMANDS-MODEL-T01.** Offline import succeeds from approved local file while unapproved download is denied.

Import locally while offline, then request download and load without leases. Preserve the registered artifact, with zero outbound calls and zero device allocations.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `model` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
