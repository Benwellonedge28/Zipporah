# Conflict-aware source comparison

**ZIP-RESEARCH-COMPARISON-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/comparison.rs`

## Required implementation behavior

Normalize claims, scopes and versions, retain corroboration and disagreement, avoid choosing solely by count.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ComparisonDecision { fn compare(&self, subject: Key, version: Key, statements: &[(Key,bool)]) -> core::result::Result<Finding, Fault>; }`

Within the same normalized predicate, scope and release, retain each source and its polarity. Both polarities yield Conflict irrespective of counts. One polarity yields Claimed. Empty evidence yields Unknown.

## Acceptance

**ZIP-RESEARCH-COMPARISON-T01.** Conflicting sources remain explicit until resolved.

For sources A and B supporting and C opposing the same version expect Conflict and three retained references.

Isolated predicate example for this fixture

```rust
#[test]
fn comparison_case() {
    let claims = [true, true, false];
    assert!(claims.contains(&true) && claims.contains(&false));
}
```
