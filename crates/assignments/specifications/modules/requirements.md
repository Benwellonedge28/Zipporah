# Acceptance requirements binding

**ZIP-ASSIGNMENTS-REQUIREMENTS-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/requirements.rs`

## Required implementation behavior

Normalize stable requirement IDs, attach exact gate refs and validate uniqueness. Plan binds immutable set; changing mandatory requirements produces a new revision and approval when scope expands.

## Interface and responsibility

Bind each stable requirement ID to one or more explicit gate IDs through borrowed `Binding<'a>` pairs. The owning registry supplies canonical, nonempty, case-sensitive identifiers. Require the validated plan to enumerate every mandatory requirement before evaluating this map. Use `requirements(plan: Digest, observed: Digest, bindings: &[Binding<'_>], available: &[&str]) -> Result<(), AssignmentError>`.

An empty map, empty ID, duplicate pair or repeated gate definition is InvalidSpec. A shared gate may cover several requirements provided each pair is unique. A changed plan gives RevisionConflict. Missing referenced definitions give EvidenceIncomplete. Extra definitions do not discharge any other obligation. Sort unique pairs by requirement bytes then gate bytes when computing the enclosing requirements digest. A changed map changes that digest and invalidates the matching plan, grant and old positive observations. The caller runs the separate [evidence checks](evidence.md) before acceptance. This predicate proves binding coverage only.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::bindings` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-REQUIREMENTS-T01.** Missing or duplicate gate and mismatched plan digest block acceptance.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
