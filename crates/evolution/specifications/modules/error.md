# Evolution outcome classes

**ZIP-EVOLUTION-ERROR-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/error.rs`

## Required implementation behavior

Classify bad proposal, unavailable baseline, denied scope, regression, missing review, stale approval and recovery blocked.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ErrorDecision { fn classify(&self, allowed: bool, baseline: bool, regressed: bool, reviewed: bool) -> core::result::Result<Option<Fault>, Fault>; }`

Resolve denied scope before missing baseline, then regression before missing review. No fault only permits continued gate checks.

## Acceptance

**ZIP-EVOLUTION-ERROR-T01.** Absent baseline cannot yield accepted improvement.

With scope but no baseline return Some(BaselineUnavailable) even when review is present.

Isolated predicate example for this fixture

```rust
#[test]
fn error_case() {
    let eligible = |baseline: bool, reviewed: bool| baseline && reviewed;
    assert!(!eligible(false, true));
}
```
