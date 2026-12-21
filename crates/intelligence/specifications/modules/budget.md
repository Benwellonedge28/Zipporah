# Resource and spend reservation

**ZIP-INTELLIGENCE-BUDGET-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/budget.rs`

## Required implementation behavior

Reserve input/output tokens, device demand and permitted cost before dispatch. Reconcile actual charge against reserved bound and preserve unknown charge state.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait BudgetDecision { fn reserve(&self, free: [u64;4], demand: [u64;4], expected: u64, current: u64) -> core::result::Result<[u64;4], Fault>; }`

Under one workspace revision compare the expected generation then checked-subtract input tokens, output tokens, device bytes and cost in provider micro-units. Return all new balances or BudgetExceeded with none applied. Persist with a single compare and swap.

## Acceptance

**ZIP-INTELLIGENCE-BUDGET-T01.** Concurrent calls cannot overcommit workspace reserve.

Two callers see 10 output tokens at revision 4 and each requests 6. One leaves 4 at revision 5. The stale caller gets Stale and a fresh retry exceeds budget.

Isolated predicate example for this fixture

```rust
#[test]
fn budget_case() {
    let reserve = |free: u64| free.checked_sub(6);
    assert_eq!(reserve(10), Some(4));
    assert_eq!(reserve(4), None);
}
```
