# Regression qualification rule

**ZIP-EVOLUTION-REGRESSION-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/regression.rs`

## Required implementation behavior

Apply reviewed criteria to comparable observations and block mandatory regressions or missing evidence before review.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait RegressionDecision { fn check(&self, safety: Gate, slowdown_bps: u64, allowed_bps: u64) -> core::result::Result<bool, Fault>; }`

Check mandatory safety before comparing basis-point slowdown against approved tolerance. Failed safety yields EvaluationRegressed. Missing safety yields ReviewRequired. Return true only within tolerance.

## Acceptance

**ZIP-EVOLUTION-REGRESSION-T01.** Changed fallback behavior that weakens safety blocks candidate.

A weaker fallback safety gate marked Failed blocks even a zero slowdown with EvaluationRegressed.

Isolated predicate example for this fixture

```rust
#[test]
fn regression_case() {
    let pass = |safe: bool, slow: u64| safe && slow <= 100;
    assert!(!pass(false, 0));
}
```
