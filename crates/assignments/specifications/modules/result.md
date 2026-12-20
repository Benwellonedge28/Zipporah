# Terminal result DTO

**ZIP-ASSIGNMENTS-RESULT-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/result.rs`

## Required implementation behavior

Represent Completed(receipts), Failed(typed cause), Cancelled(cleanup status) or Blocked(reason). Attach durable revision and redacted evidence IDs. No optional success synthesized from missing fields.

## Interface and responsibility

Use `decode<'a>(tag: &str, reason: Option<Reason>, revision: u64, settled: bool, effects: &'a [Digest], evidence: &'a [Digest]) -> Result<Reported<'a>, AssignmentError>` on already bounded, authorized v1 fields. The typed reason vocabulary in this projection is Invalid, Denied and Unverified. Preserve underlying failure details separately behind restricted evidence references. Effects and evidence are immutable opaque receipt digests in committed order. The owner verifies their existence and candidate binding before this call.

Match lowercase tags exactly. Completed requires settlement, no failure reason and at least one verified evidence receipt. Failed requires settlement and one typed reason. Cancelled requires settlement without a reason. Blocked requires a reason and may retain pending work. An unsettled terminal request returns EvidenceIncomplete. Reject unknown tags, reason combinations or absent completed evidence as InvalidSpec. Do not translate an unknown value into a successful result. Preserve every committed effect on cancellation. A projection never authorizes a state transition. The owning [acceptance gate](acceptance.md) verifies full coverage independently.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::outcomes` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-RESULT-T01.** Deserialize unknown mandatory outcome and fail; committed effect remains visible on cancellation.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
