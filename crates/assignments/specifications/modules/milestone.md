# Aggregate progress milestone

**ZIP-ASSIGNMENTS-MILESTONE-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the pure decision boundary.

**Planned source:** `crates/assignments/src/milestone.rs`

## Evidence reduction

`Gate<'a>` borrows a nonempty canonical gate ID and carries an aggregate revision (u64), immutable Foundation plan Digest and a verified flag. The trusted verification adapter sets that flag only after authenticating the receipt, resolving the artifact and applying its required gate. It cannot be populated directly from author assertions. Resolve a milestone name through the pinned plan before calling `reached(required: &[&str], observed: &[Gate<'_>], revision: u64, plan: Digest) -> Result<bool, AssignmentError>`.

The required slice contains every mandatory task-success and requirement gate for this milestone. Empty sets and empty or duplicate IDs in either list are InvalidSpec. Compare IDs byte-for-byte within the plan. Every required ID needs exactly one verified observation from the specified revision and digest. Missing, stale, failed or unverified evidence gives false. Unrelated observations cannot make up a missing gate. A false result describes progress only. The verifier retains specific failure reasons.

Run on one authorized snapshot. The function borrows already bounded slices, performs at most quadratic comparisons, takes no locks and emits no event. Discard the result if its snapshot changes before a transition. The [state transition](transitions.md) owns mutation and authorization.

## Acceptance

**ZIP-ASSIGNMENTS-MILESTONE-T01.** Missing evidence keeps milestone pending even with all tasks reported executed.

Run the `milestone` test in the [executable reference](../../../../contracts/acceptance/assignments/decisions.rs) through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The owner of failures is the [assignment error contract](error.md). The reference imports Foundation and mirrors only the error variants it exercises. No application dependency or service port is added.

Independent semantic review of the proposed signature, caller preconditions and negative fixtures remains open. [Assignment lifecycle](../../../../specifications/1200-assignments/assignments.md) and storage integration must be verified separately before production use.
