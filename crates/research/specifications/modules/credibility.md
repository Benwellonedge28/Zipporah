# Evidence quality assessment

**ZIP-RESEARCH-CREDIBILITY-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/credibility.rs`

## Required implementation behavior

Use declared evidence criteria for directness, authority, scope and freshness; preserve uncertainty and separated sources.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CredibilityDecision { fn independent(&self, primary_roots: &[Key], qualified: bool) -> core::result::Result<u64, Fault>; }`

Require current evidence criteria covering directness, publisher and freshness. Count distinct inspected primary roots only. Unqualified evidence contributes zero. A shared origin counts once even with multiple publishers.

## Acceptance

**ZIP-RESEARCH-CREDIBILITY-T01.** Multiple derivative sources cannot be counted as independent primary evidence.

Two derivatives of P and one of Q resolve to [P,P,Q]. Expect 2 when qualified and 0 otherwise.

Isolated predicate example for this fixture

```rust
#[test]
fn credibility_case() {
    let roots = ["P", "P", "Q"]
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(roots.len(), 2);
}
```
