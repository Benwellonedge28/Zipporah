# Bounded canonical encoding

**ZIP-INTEROPERABILITY-SERIALIZATION-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/serialization.rs`

## Required implementation behavior

Validate schema, units and byte/depth quota before decoding, preserve IDs/digests and reject duplicate mandatory keys.

## Acceptance

**ZIP-INTEROPERABILITY-SERIALIZATION-T01.** Oversized or duplicate-key input fails before downstream invocation.

## Proposed decision port

Reject a declared size over session limits before reserving memory. Require exact frame length and strict negotiated codec, reject duplicate keys, excessive nesting and invalid units. Return digest of validated frame.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the frame predicate. Run the full scenario separately against the owning adapter.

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
    fn decode_frame(
        &mut self,
        declared_bytes: u64,
        frame: &[u8],
        max_depth: u16,
    ) -> Result<Hash, Failure>;
}

#[test]
fn frame_boundary() {
    let check = |declared: u64, cap: u64| declared <= cap;
    assert!(check(1, 2));
    assert!(!check(2, 1));
}
```

## Service fixture

Limit 4 with declared 5 gives Limit before payload read. Duplicate request IDs in one object give InvalidEnvelope and no gateway call.
