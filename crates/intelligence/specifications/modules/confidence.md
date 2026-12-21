# Confidence calibration boundary

**ZIP-INTELLIGENCE-CONFIDENCE-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/confidence.rs`

## Required implementation behavior

Record provider score with scale, definition and calibration provenance; absent score remains unknown. Never manufacture confidence from text.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ConfidenceDecision { fn score(&self, value_bps: Option<u16>, scale: Key, calibration: Option<Key>) -> core::result::Result<Option<u16>, Fault>; }`

Preserve absence. Accept only normalized basis points up to 10000 with an identified provider scale and calibration. Uncalibrated scores remain raw annotations and return None.

## Acceptance

**ZIP-INTELLIGENCE-CONFIDENCE-T01.** Missing score is not replaced with a plausible probability.

No score with a known scale gives None. A calibrated 10001 yields InvalidOutput.

Isolated predicate example for this fixture

```rust
#[test]
fn confidence_case() {
    let score = |v: Option<u16>| v.filter(|x| *x <= 10000);
    assert_eq!(score(None), None);
}
```
