# Evidence-bound research synthesis

**ZIP-RESEARCH-SYNTHESIS-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/synthesis.rs`

## Required implementation behavior

Connect each factual conclusion to qualified sources, label inferences/unknowns and preserve contradictory findings.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait SynthesisDecision { fn label(&self, comparison: Finding, verified: bool, inferred: bool) -> core::result::Result<Finding, Fault>; }`

Preserve Conflict and Unknown first. Label derived conclusions Inferred. Return Observed only for a directly verified observation with matching claim and span. Leave other nonderived claims Claimed.

## Acceptance

**ZIP-RESEARCH-SYNTHESIS-T01.** Unsupported claim omitted or labeled unverified.

A claim with no references starts Unknown and stays Unknown even with an optimistic verification flag.

Isolated predicate example for this fixture

```rust
#[test]
fn synthesis_case() {
    let observed = |refs: usize, verified: bool| refs > 0 && verified;
    assert!(!observed(0, true));
}
```
