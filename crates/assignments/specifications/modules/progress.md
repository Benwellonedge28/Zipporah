# Durable progress view

**ZIP-ASSIGNMENTS-PROGRESS-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the pure decision boundary.

**Planned source:** `crates/assignments/src/progress.rs`

## Consistent projection

`Snapshot<'a>` contains revision u64, Foundation plan Digest, `units: &'a [Unit]` and prefix u64. Unit is Pending, Staged, Blocked or Verified. The store supplies a single pinned, authorized generation. `project(v: &Snapshot<'_>) -> Result<Progress, AssignmentError>` returns the same revision and plan, disjoint u64 counts named verified, staged, blocked and pending, plus `next: Option<u64>`. The cursor combines that revision and plan with the next one-based unverified unit. The reporting adapter binds it to the request scope. It is never a resume capability.

Convert slice length to u64 or return Overflow. Prefix larger than total, a gap before the prefix or a verified unit beyond it returns CorruptCheckpoint. Count each unit once. The validated total bounds every counter. Return None after the final unit, otherwise checked prefix plus one. This is a logical next unit even if blocked. Eligibility belongs to the scheduler. Empty input with prefix zero returns four zeros and no next unit.

Use linear time and constant auxiliary space. Hold a read guard or immutable owned snapshot through the scan. A concurrent writer can replace the current generation without changing the reader's view. Release the guard before output or waiting. On cancellation discard the projection. Never write a checkpoint, receipt or event from this query.

## Acceptance

**ZIP-ASSIGNMENTS-PROGRESS-T01.** Concurrent subtask commit cannot splice counts from different generations.

Run the `progress` test in the [executable reference](../../../../contracts/acceptance/assignments/decisions.rs) through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The owner of failures is the [assignment error contract](error.md). The reference imports Foundation and mirrors only the error variants it exercises. No application dependency or service port is added.

Independent semantic review of the proposed signature, caller preconditions and negative fixtures remains open. [Assignment lifecycle](../../../../specifications/1200-assignments/assignments.md) and storage integration must be verified separately before production use.
