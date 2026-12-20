# Mesh command adapter

**ZIP-CLI-COMMANDS-MESH-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/mesh.rs`

## Required implementation behavior

Join using explicit invitation reference after node and egress policy checks. Nodes and status are scoped reads. Do not enable discovery automatically.

## Decision and failure order

Reject disabled mesh, offline policy or missing invitation authority before discovery, resolution or socket creation. Resolve the invitation inside the adapter only. Reconcile lost enrollment by the original request identity before any retry.

## Acceptance

**ZIP-CLI-COMMANDS-MESH-T01.** No authorized invitation or offline mode yields denial before network.

Use a counting resolver and transport. Require zero calls under offline policy even with an otherwise valid invitation. Inspect both streams for invitation material.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `mesh` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
