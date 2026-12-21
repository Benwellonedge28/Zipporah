# Bounded alternative candidates

**ZIP-REASONING-ALTERNATIVES-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/alternatives.rs`

## Required implementation behavior

Generate or accept scoped options, normalize identity and deduplicate with retained source. Preserve meaningful conflicts.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait AlternativesDecision { fn distinct(&self, options: &[(Key,Key)]) -> core::result::Result<u64, Fault>; }`

Use canonical option keys paired with source keys. Count each option once while retaining all provenance pairs for review. Conflicting payloads receive distinct option keys.

## Acceptance

**ZIP-REASONING-ALTERNATIVES-T01.** Repeating same option does not skew ranking.

Pairs (A,X),(A,Y),(B,Y) give 2 distinct alternatives with 3 retained source associations.

Isolated predicate example for this fixture

```rust
#[test]
fn alternatives_case() {
    let keys = [("A", "X"), ("A", "Y"), ("B", "Y")]
        .map(|x| x.0)
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), 2);
}
```
