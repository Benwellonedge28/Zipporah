# Deterministic model selection

**ZIP-INTELLIGENCE-SELECTION-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/selection.rs`

## Required implementation behavior

Compare admitted candidates using configured order and stable identifiers with declared capability fit. Preserve tie behavior and provider status.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait SelectionDecision { fn choose(&self, admitted: &[Route]) -> core::result::Result<Key, Fault>; }`

Order qualified routes by nonlocal flag, ascending configured preference, provider ID, model ID and route ID. Return the first route ID. Missing qualified routes yield NoRoute.

## Acceptance

**ZIP-INTELLIGENCE-SELECTION-T01.** Changing input order leaves selected route stable.

Swap equal-preference local entries with provider keys A and B. Both orders select A for A less than B.

Isolated predicate example for this fixture

```rust
#[test]
fn selection_case() {
    let mut routes = [(1, "B"), (1, "A")];
    let best = routes.iter().min().copied();
    routes.reverse();
    assert_eq!(best, routes.iter().min().copied());
    assert_eq!(best, Some((1, "A")));
}
```
