# Aggregate construction

**ZIP-ASSIGNMENTS-ASSIGNMENT-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/assignment.rs`

## Required implementation behavior

Use a principal-kind Identifier for the actor. Pin repository ID/base, scope, requirements, revision and actor. Initial state is Submitted and grants are absent until verified.

## Interface and responsibility

Call `create(spec: ValidatedSpec<'_>, actor: Identifier, id: AssignmentId) -> Result<AssignmentDraft<'_>, AssignmentError>` after validating the input and authenticating the actor. This construction path is owner-submitted only. Delegated submissions require their own explicit governance decision. Reject a different owner or actor as ScopeDenied. There is no fallback owner. The returned draft retains the typed assignment ID, validated owner, pinned base, borrowed input and initial revision 1. A draft represents Submitted by construction and has no grant or runnable lease.

Consume the draft within the input lifetime. The aggregate writer copies the validated fields into admitted storage and requires the assignment key to be absent. Commit the Submitted record, creation command receipt and one event together. Identity collision with a different request is Conflict. Resolve a matching receipt before attempting insertion. An ambiguous commit requires reconciliation. No policy, task or provider call is made by construction. Reference [persistence](persistence.md) for key encoding and receipt fencing.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::construction` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-ASSIGNMENT-T01.** Missing pinned base or owner produces no persisted aggregate.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
