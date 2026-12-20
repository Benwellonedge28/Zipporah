# Nested work accounting

**ZIP-ASSIGNMENTS-SUBTASK-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `crates/assignments/src/subtask.rs`

## Required implementation behavior

Subtask inherits intersection of parent scope and explicit subtask budget. Use parent-relative stable key, bounded nesting and no new privileged effects from a child declaration.

## Interface and responsibility

The parent supplies a stable task key, child-local nonzero node, current nesting depth, admitted maximum, remaining parent allowance and explicit child demand in the same unit. `admit_child` checks the requested operation against inherited scope first, then increments depth with checked arithmetic. Deny depth overflow as Overflow. An excessive depth or demand is BudgetUnavailable. Retain the parent key and its scope. The child key is the ordered pair of parent key and child-local number. The child cannot introduce a new effect class or new destination.

Composition repeats the bound check across all resource dimensions under one parent reservation fence. A failed dimension rolls back the entire reservation. Parent balance must still cover the sum of active children at publication. Keep checkpoint sequences under distinct child keys. Completion never implies a verified parent checkpoint. A cancelled child releases only after settlement under the current cleanup epoch. A scalar example in isolation cannot establish joint reservation safety.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::child` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-SUBTASK-T01.** Subtask budget exceeding parent denies, while completion advances only its own checkpoint.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
