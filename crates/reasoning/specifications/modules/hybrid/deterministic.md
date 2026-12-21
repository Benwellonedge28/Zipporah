# Reproducible reasoning stage

**ZIP-REASONING-HYBRID-DETERMINISTIC-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/hybrid/deterministic.rs`

## Required implementation behavior

Apply pinned rules and bounded evaluation to exact inputs, preserve observed trace and failure reason.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait HybridDeterministicDecision { fn winner(&self, rules: Key, traces: &[(Key,i64)]) -> core::result::Result<Option<Key>, Fault>; }`

Verify trace references against the same rule revision. Maximize integer priority with ascending rule key as tie breaker after resolving contradictory rules. Empty input yields None.

## Acceptance

**ZIP-REASONING-HYBRID-DETERMINISTIC-T01.** Reordering equivalent input yields identical result.

At equal priority 2, both permutations of B and A return Some(A) for A less than B.

Isolated predicate example for this fixture

```rust
#[test]
fn hybrid_deterministic_case() {
    let winner = |r: [(i64, char); 2]| r.into_iter().min_by_key(|x| (std::cmp::Reverse(x.0), x.1));
    assert_eq!(winner([(2, 'B'), (2, 'A')]), Some((2, 'A')));
}
```
