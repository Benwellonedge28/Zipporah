# Uncertainty and abstention

**ZIP-REASONING-UNCERTAINTY-001 · v1.0 · Owner:** Reasoning maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/reasoning/src/uncertainty.rs`

## Required implementation behavior

Record support, unknown and conflicting evidence with calibrated interpretation where available; avoid invented probabilities.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait UncertaintyDecision { fn support(&self, positive: u64, negative: u64, calibrated_bps: Option<u16>) -> core::result::Result<Support, Fault>; }`

Reject scores above 10000 basis points. Positive and negative evidence together yield Conflict irrespective of calibration. Neither yields Unknown. Otherwise distinguish Supported and Refuted.

## Acceptance

**ZIP-REASONING-UNCERTAINTY-T01.** Contradiction with no resolution triggers abstention.

Counts (1,1) with no calibration return Conflict. Feed this to decision and require Abstain.

Isolated predicate example for this fixture

```rust
#[test]
fn uncertainty_case() {
    let abstain = |a: u64, b: u64| a > 0 && b > 0;
    assert!(abstain(1, 1));
}
```
