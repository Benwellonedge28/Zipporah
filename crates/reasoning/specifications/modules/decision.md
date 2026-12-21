# Qualified recommendation

**ZIP-REASONING-DECISION-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/decision.rs`

## Required implementation behavior

Compare alternatives and explicit criteria with provenance and uncertainty. Return abstention for unresolved mandatory evidence.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait DecisionDecision { fn decide(&self, options: &[(Key,i64)], mandatory_known: bool, contradictory: bool) -> core::result::Result<Verdict, Fault>; }`

Abstain on missing mandatory evidence, contradictions, no eligible options or nonunique maximum score. Otherwise return Suggest for the unique best option with its evidence record.

## Acceptance

**ZIP-REASONING-DECISION-T01.** Tied contradictory conclusions do not become fabricated certainty.

Opposed options A and B both score 7. Expect Abstain and both references retained.

Isolated predicate example for this fixture

```rust
#[test]
fn decision_case() {
    let scores = [7, 7];
    let best = scores.iter().max().unwrap();
    assert_ne!(scores.iter().filter(|s| *s == best).count(), 1);
}
```
