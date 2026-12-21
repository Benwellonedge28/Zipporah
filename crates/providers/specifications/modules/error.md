# Provider error taxonomy

**ZIP-PROVIDERS-ERROR-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/error.rs`

## Required implementation behavior

Keep upstream class and typed redacted status, separating unavailable, unauthorized, unsupported, rate limited and unknown mutation.

## Decision and ownership

Preserve safe upstream class and strip bodies and headers. Retry reads only within their remaining deadline.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Respond,
    Reconcile,
    Denied,
    RateLimited,
    Unavailable,
}
pub(crate) fn classify(
    unknown_write: bool,
    authorized: bool,
    throttled: bool,
    available: bool,
) -> Decision {
    if unknown_write {
        return Decision::Reconcile;
    }
    if !authorized {
        return Decision::Denied;
    }
    if throttled {
        return Decision::RateLimited;
    }
    if !available {
        return Decision::Unavailable;
    }
    Decision::Respond
}
#[test]
fn check_classify() {
    assert_eq!(classify(false, true, false, true), Decision::Respond);
    assert_eq!(classify(false, true, true, true), Decision::RateLimited);
    assert_eq!(classify(true, true, false, true), Decision::Reconcile);
}
```

## Acceptance

**ZIP-PROVIDERS-ERROR-T01.** Rate limiting does not turn a capability into unsupported.
