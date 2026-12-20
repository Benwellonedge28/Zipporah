# Task identity and attempts

**ZIP-ASSIGNMENTS-TASK-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the pure decision boundary.

**Planned source:** `crates/assignments/src/task.rs`

## Completion decision

`TaskKey` pairs [AssignmentId](identifier.md) and a plan-local [Node](dependency.md). `Attempt` contains that key, revision u64, epoch NonZeroU64, exclusive monotonic expiry tick u64 and NodeState. Under a live owner and the current plan, call `finish(current: Attempt, key: TaskKey, epoch: NonZeroU64, revision: u64, now: u64, proof: bool) -> Result<Attempt, AssignmentError>`. Production callers must derive proof from trusted verifier evidence bound to the task, plan, epoch, candidate and policy. Do not decode a worker-supplied Boolean as proof.

Check task identity first (InvalidSpec). A mismatched epoch or now at or beyond expiry is LeaseLost. A different revision or non-Running state is RevisionConflict. Missing verification is EvidenceIncomplete. Increment revision with checked arithmetic or return Overflow. Return a copy in Verified state with all other fields unchanged. This pure function uses fixed space and makes no clock read. Supply now from the same monotonic domain. After restart re-establish ownership and issue a fresh epoch before accepting work.

The [aggregate writer](persistence.md) checks authorization, original receipt, active plan and stop fences first. Run this decision inside the writer and condition the durable update on the same state, revision and epoch. Persist the new state, retained evidence, command receipt and task event atomically. A race that changes a guard discards the proposal. A lost reply must reconcile the original receipt. Completion does not advance a document checkpoint without [unit evidence](checkpoint.md).

## Acceptance

**ZIP-ASSIGNMENTS-TASK-T01.** Lease expired then reclaimed; old result cannot advance the task.

Run the `task` test in the [executable reference](../../../../contracts/acceptance/assignments/decisions.rs) through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The owner of failures is the [assignment error contract](error.md). The reference imports Foundation and mirrors only the error variants it exercises. No application dependency or service port is added.

Independent semantic review of the proposed signature, caller preconditions and negative fixtures remains open. [Assignment lifecycle](../../../../specifications/1200-assignments/assignments.md) and storage integration must be verified separately before production use.
