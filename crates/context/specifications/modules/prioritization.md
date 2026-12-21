# Selection precedence

**ZIP-CONTEXT-PRIORITIZATION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/prioritization.rs`

## Required implementation behavior

Pin mandatory policy, user requirements, applicable instructions and verified evidence ahead of optional content. Stable tie-break by canonical source ID and span.

## Decision contract

Implement `fn order(&mut self, items: &[Item]) -> Result<Vec<Key>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Use policy, requirements, applicable instructions, mandatory evidence and optional data in that order. Compare relevance only within a class, then digest, source and span ascending. Keep trust separate from score.

## Acceptance

**ZIP-CONTEXT-PRIORITIZATION-T01.** A high-relevance untrusted snippet cannot displace mandatory policy.

Rank a source at maximum score and policy at zero. Expect policy first and unchanged trust tags.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_order() {
    let mut v = [(4, 0), (0, 255)];
    v.sort();
    assert_eq!(v[0].0, 0);
}
```
