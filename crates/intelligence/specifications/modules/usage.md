# Observed token and resource usage

**ZIP-INTELLIGENCE-USAGE-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/usage.rs`

## Required implementation behavior

Capture adapter-reported counters, tokenizer/thread context, estimate versus actual, and reconcile unknown provider receipt. Avoid treating absent usage as zero.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait UsageDecision { fn settle(&self, estimate: u64, reported: Option<u64>, receipt: Option<Key>, reserved: u64) -> core::result::Result<Option<u64>, Fault>; }`

Keep the tokenizer and request identity with the estimate. Actual charge requires both the reported count and matched receipt. Unknown charge returns None. Over-reservation usage yields BudgetExceeded and a reconciliation finding.

## Acceptance

**ZIP-INTELLIGENCE-USAGE-T01.** Provider omission keeps accounting unresolved until classified.

With estimate 10 and no provider counters expect None. Explicit zero with matched receipt returns Some(0).

Isolated predicate example for this fixture

```rust
#[test]
fn usage_case() {
    let actual = |n: Option<u64>, receipt: bool| n.filter(|_| receipt);
    assert_eq!(actual(None, true), None);
    assert_eq!(actual(Some(0), true), Some(0));
}
```
