# Versioned provider qualifications

**ZIP-PROVIDERS-CAPABILITIES-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/capabilities.rs`

## Required implementation behavior

Distinguish supported, unsupported and unknown for exact operations and format versions. Capability is independent from availability and rate limit.

## Decision and ownership

Preserve the exact version capability record across probe and quota failures.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Available,
    Unknown,
    Unsupported,
    Unavailable,
    RateLimited,
}
pub(crate) fn support(known: bool, qualified: bool, healthy: bool, rate_ok: bool) -> Decision {
    if !known {
        return Decision::Unknown;
    }
    if !qualified {
        return Decision::Unsupported;
    }
    if !healthy {
        return Decision::Unavailable;
    }
    if !rate_ok {
        return Decision::RateLimited;
    }
    Decision::Available
}
#[test]
fn check_support() {
    assert_eq!(support(true, true, true, true), Decision::Available);
    assert_eq!(support(true, true, false, true), Decision::Unavailable);
    assert_eq!(support(true, true, true, false), Decision::RateLimited);
}
```

## Acceptance

**ZIP-PROVIDERS-CAPABILITIES-T01.** Unhealthy provider with known capability remains supported but unavailable.
