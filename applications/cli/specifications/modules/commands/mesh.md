# Mesh command adapter

**ZIP-CLI-COMMANDS-MESH-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/mesh.rs`

## Required implementation behavior

Join using explicit invitation reference after node and egress policy checks. Nodes and status are scoped reads. Do not enable discovery automatically.

## Decision and failure order

Reject disabled mesh, offline policy or missing invitation authority before discovery, resolution or socket creation. Resolve the invitation inside the adapter only. Reconcile lost enrollment by the original request identity before any retry.

## Typed adapter contract

Use `Join(invitation), Nodes, MeshStatus` from the [gateway contract](../../../specifications/gateway.md). Join uses Create. Reads use Read. Treat the invitation as an opaque reference and exclude it from diagnostics. The counting peer admits a join only after both connectivity policy and invitation checks. A committed enrollment cannot authorize another join.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::mesh` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-MESH-T01.** No authorized invitation or offline mode yields denial before network.

Use a counting resolver and transport. Require zero calls under offline policy even with an otherwise valid invitation. Inspect both streams for invitation material.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `mesh` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
