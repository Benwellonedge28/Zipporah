# Canonical protocol envelope

**ZIP-INTEROPERABILITY-PROTOCOL-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/protocol.rs`

## Required implementation behavior

Pin request ID, protocol version, capability, scope, data classification and typed payload. Reject missing required fields before effects.

## Acceptance

**ZIP-INTEROPERABILITY-PROTOCOL-T01.** Unknown mandatory field fails schema.

## Proposed decision port

Require nonzero request identity and session-bound version, operation, class and scope. Reject any mandatory bit outside the negotiated mask. Preserve the request ID on success and correlate errors without echoing payload.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the required predicate. Run the full scenario separately against the owning adapter.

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
    fn validate_envelope(
        &mut self,
        request: Id,
        major: u16,
        minor: u16,
        workspace: Id,
        operation: u16,
        class: u16,
        required: u64,
        payload: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn required_boundary() {
    let check = |bits: u64, supported: u64| bits & supported == bits;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Negotiated mask 3 with required mask 4 gives InvalidEnvelope and zero dispatches.
