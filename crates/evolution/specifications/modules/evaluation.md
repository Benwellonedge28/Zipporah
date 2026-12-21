# Independent candidate evaluation

**ZIP-EVOLUTION-EVALUATION-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/evaluation.rs`

## Required implementation behavior

Compare exact baseline/candidate against mandatory quality and safety gates. Preserve skipped, inconclusive and failed states.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait EvaluationDecision { fn assess(&self, mandatory: &[Gate], comparable: bool) -> core::result::Result<Gate, Fault>; }`

Require comparable pinned manifests. Preserve all gate outcomes. Return Failed if any mandatory gate failed, then Inconclusive for missing or uncertain evidence, then Skipped on any skip. Only all passed yields Passed.

## Acceptance

**ZIP-EVOLUTION-EVALUATION-T01.** Positive performance result cannot override failed compliance gate.

A speed gain paired with failed compliance produces Failed. A missing gate produces Inconclusive.

Isolated predicate example for this fixture

```rust
#[test]
fn evaluation_case() {
    assert!(![true, false].iter().all(|gate| *gate));
}
```
