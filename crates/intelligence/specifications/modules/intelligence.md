# Typed intelligence invocation

**ZIP-INTELLIGENCE-INTELLIGENCE-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/intelligence.rs`

## Required implementation behavior

Validate request and context digest, reserve limits, select approved route and return observed result or partial failure. Audit chosen provider and usage.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait IntelligenceDecision { fn dispatch(&self, request: Key, context: Key, route: Key, reservation: Option<Key>, pinned: bool) -> core::result::Result<Key, Fault>; }`

Recheck the context and route binding at handoff. Reject drift as Stale. Require a live finite reservation linked to this request before returning the chosen route for audited generation.

## Acceptance

**ZIP-INTELLIGENCE-INTELLIGENCE-T01.** Request without finite admitted envelope never dispatches.

An unreserved request yields BudgetExceeded with zero dispatches. A stale pin fails before charging.

Isolated predicate example for this fixture

```rust
#[test]
fn intelligence_case() {
    let dispatch = |reservation: Option<u8>, pin: bool| pin && reservation.is_some();
    assert!(!dispatch(None, true));
}
```
