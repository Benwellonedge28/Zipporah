# Current grant gate

**ZIP-ASSIGNMENTS-AUTHORIZATION-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/authorization.rs`

## Required implementation behavior

Check authenticated actor, grant expiry/epoch, scope and exact plan/operation constraints immediately before effect claim. Persist grant reference, never token material.

## Interface and responsibility

Use `authorize(g: &Grant<'_>, c: &Claim<'_>) -> Result<Digest, AssignmentError>` in the authenticated claim path. Composition supplies both values from the same current policy snapshot. Grant binds typed principal and workspace, plan and canonical effect digests, reference digest, expiry, epoch and scope. Claim carries the authenticated identities, recomputed digests, trusted time in the grant clock domain, live epoch, effective policy and concrete operation. The effect digest covers the method, resolved target, immutable bytes and operation identity. Never accept it from an untrusted worker without recomputation.

Verify types, principal, workspace, plan, operation, exclusive expiry and exact epoch before checking the [scope intersection](scope.md). Return ScopeDenied for any failed authority comparison without revealing the mismatching value. On success return only the grant reference. This value supports auditing and cannot authorize a later request. The governance port must linearize claim with the checked epoch and invalidate a decision if any input changes before submission. Recheck revocation on every new effect including retries. Reconcile already submitted operations under their original identity. Never hold a storage writer while waiting for a provider.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::authorization` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-AUTHORIZATION-T01.** Revoke between verification and push and confirm publication is denied.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
