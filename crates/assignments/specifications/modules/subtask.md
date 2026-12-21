# Nested work accounting

**ZIP-ASSIGNMENTS-SUBTASK-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the reference boundary. Independent review remains open.

**Planned source:** `crates/assignments/src/subtask.rs`

## Required implementation behavior

Subtask inherits intersection of parent scope and explicit subtask budget. Use parent-relative stable key, bounded nesting and no new privileged effects from a child declaration.

## Interface and responsibility

The parent supplies a stable task key, child-local nonzero node, current nesting depth, admitted maximum, remaining parent allowance and explicit child demand in the same unit. `admit_child` checks the requested operation against inherited scope first, then increments depth with checked arithmetic. Deny depth overflow as Overflow. An excessive depth or demand is BudgetUnavailable. Retain the parent key and its scope. The child key is the ordered pair of parent key and child-local number. The child cannot introduce a new effect class or new destination.

Composition repeats the bound check across all resource dimensions under one parent reservation fence. A failed dimension rolls back the entire reservation. Parent balance must still cover the sum of active children at publication. Keep checkpoint sequences under distinct child keys. Completion never implies a verified parent checkpoint. A cancelled child releases only after settlement under the current cleanup epoch. A scalar example in isolation cannot establish joint reservation safety.

The [reservation fixture](../../../../contracts/acceptance/assignments/reservations.rs) uses Ledger<D,N> for D ordered u64 dimensions and N retained receipts per parent. Both bounds are positive and fixed at admission. Inject an immutable parent scope and a nonzero epoch and revision. Under exclusive access, authenticate and bind the request digest to the entire operation, actor, parent, child, revision and demand. Check epoch and scope before returning an existing matching reservation with its current checkpoint. Changed demand or fingerprint conflicts. Otherwise compare revision and compute all balances in scratch before replacing any field. A full ledger denies admission. Never evict replay records to admit new work.

Settlement requires verified cleanup and evidence from the caller, the same epoch, and a nonzero child checkpoint. Refund once and increment revision with checked arithmetic. Repeating that checkpoint is harmless and a different checkpoint conflicts. Retain the child slot. No parent checkpoint is writable here. The competing_children test serializes two contenders, checks denial without partial debit, stale cleanup, exact refund and isolated checkpoints. Durable publication must atomically persist balances, revision and receipt under the storage fence. Reload all three on recovery before accepting requests.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::child` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-SUBTASK-T01.** Subtask budget exceeding parent denies, while completion advances only its own checkpoint.
