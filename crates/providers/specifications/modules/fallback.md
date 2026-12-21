# Explicit compatible fallback

**ZIP-PROVIDERS-FALLBACK-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/fallback.rs`

## Required implementation behavior

Only consider pre-approved provider and data scope; classify unknown prior effect before retry; local-only never becomes remote.

## Decision and ownership

Consider only confirmed no-effect failures or reads. Recheck disclosure and cost before selecting another route.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Revalidate,
    Reconcile,
    Offline,
    Denied,
}
pub(crate) fn alternative(
    effect_known: bool,
    local_only: bool,
    remote: bool,
    approved: bool,
) -> Decision {
    if !effect_known {
        return Decision::Reconcile;
    }
    if local_only && remote {
        return Decision::Offline;
    }
    if !approved {
        return Decision::Denied;
    }
    Decision::Revalidate
}
#[test]
fn check_alternative() {
    assert_eq!(alternative(true, true, false, true), Decision::Revalidate);
    assert_eq!(alternative(true, true, true, true), Decision::Offline);
    assert_eq!(alternative(false, true, false, true), Decision::Reconcile);
}
```

## Acceptance

**ZIP-PROVIDERS-FALLBACK-T01.** Unavailable local adapter emits no outbound request.
