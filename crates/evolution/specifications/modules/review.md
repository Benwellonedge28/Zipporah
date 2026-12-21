# Independent review record

**ZIP-EVOLUTION-REVIEW-001 · v1.0 · Owner:** Evolution maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/evolution/src/review.rs`

## Required implementation behavior

Bind actual reviewer identity, evidence and findings to exact candidate, requiring independence and explicit disposition.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ReviewDecision { fn independent(&self, author: Key, reviewer: Key, candidate: Key, reviewed: Key, open_findings: u64) -> core::result::Result<bool, Fault>; }`

Resolve stable actor identities across aliases. Reject drift as Stale. Require an independent human reviewer and explicit closure of every finding. Missing disposition counts as open.

## Acceptance

**ZIP-EVOLUTION-REVIEW-T01.** Author and reviewer sharing same actor cannot satisfy independent gate.

Author and reviewer both resolve to A with zero open findings. Return false.

Isolated predicate example for this fixture

```rust
#[test]
fn review_case() {
    let independent = |a: u8, r: u8, open: u64| a != r && open == 0;
    assert!(!independent(1, 1, 0));
}
```
