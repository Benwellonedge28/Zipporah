# Protocol adapter facade

**ZIP-INTEROPERABILITY-LIB-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/lib.rs`

## Required implementation behavior

Expose versioned negotiation and typed protocol ports. Connecting a remote server requires explicit launch and authority.

## Acceptance

**ZIP-INTEROPERABILITY-LIB-T01.** Import does not start a listener or contact provider.

## Proposed decision port

Expose compiled and qualified protocol bits after masking unverified ULABI. No descriptor may start a server, session or provider.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the advertise predicate. Run the full scenario separately against the owning adapter.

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
    fn describe(&mut self, compiled: u32, qualified: u32, ulabi_mask: u32) -> Result<u32, Failure>;
}

#[test]
fn advertise_boundary() {
    let check = |qualified: bool, experimental: bool| qualified && !experimental;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

Compiled 7 and qualified 7 with ULABI mask 4 gives 3 and zero listeners.
