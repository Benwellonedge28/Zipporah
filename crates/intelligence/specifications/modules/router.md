# Approved provider routing

**ZIP-INTELLIGENCE-ROUTER-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/router.rs`

## Required implementation behavior

Filter by policy, locality, credential reference, model contract, budgets and fresh capability. Pin route and diagnostics before dispatch.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait RouterDecision { fn route(&self, routes: &[Route], offline: bool) -> core::result::Result<Key, Fault>; }`

Discard unqualified candidates including stale credentials and incompatible budgets. Remove nonlocal routes offline before any provider resolution. Minimize the selection tuple. No survivor yields NoRoute.

## Acceptance

**ZIP-INTELLIGENCE-ROUTER-T01.** Offline request triggers no DNS or remote inference.

Offer one approved remote and one denied local while offline. Expect NoRoute and zero DNS calls.

Isolated predicate example for this fixture

```rust
#[test]
fn router_case() {
    let routes = [(false, true), (true, false)];
    assert_eq!(
        routes
            .into_iter()
            .filter(|(local, ok)| *local && *ok)
            .count(),
        0
    );
}
```
