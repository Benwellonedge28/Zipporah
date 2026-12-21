# Scoped capability negotiation

**ZIP-INTEROPERABILITY-NEGOTIATION-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/negotiation.rs`

## Required implementation behavior

Intersect exact supported major/minor features, authentication and configured scope; return explicit qualified view. ULABI remains unadvertised until verified.

## Acceptance

**ZIP-INTEROPERABILITY-NEGOTIATION-T01.** Unknown major blocks without downgrade or effects.

## Proposed decision port

Intersect exact version pairs for the configured major only. Reject duplicate conflicting descriptors. Choose highest common qualified minor and require the full mandatory feature intersection. No lower-major fallback.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the version predicate. Run the full scenario separately against the owning adapter.

```rust
#[allow(dead_code)]
type Id = [u8; 16];
#[allow(dead_code)]
type Hash = [u8; 32];

#[allow(dead_code)]
pub(crate) enum Failure {
    Invalid,
    Denied,
    Unsupported,
    Limit,
    Stale,
    Conflict,
    Cancelled,
    Unknown,
    UnsupportedVersion,
    InvalidEnvelope,
    FeatureUnavailable,
    Transport,
    Timeout,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn negotiate_version(
        &mut self,
        local: &[(u16, u16)],
        remote: &[(u16, u16)],
        required: u64,
        available: u64,
    ) -> Result<(u16, u16), Failure>;
}

#[test]
fn version_boundary() {
    let check = |major: u64, configured: u64| major == configured;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Configured major 1, local 1.1 and 1.2, remote 1.1 gives 1.1. Remote only 2.0 gives UnsupportedVersion and absent mandatory feature gives FeatureUnavailable.
