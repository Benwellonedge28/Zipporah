# Protocol error vocabulary

**ZIP-INTEROPERABILITY-ERROR-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/error.rs`

## Required implementation behavior

Distinguish unsupported major, bad schema, denied capability, transport error, quota, timeout and unknown effect. Redact sensitive addresses and payloads.

## Acceptance

**ZIP-INTEROPERABILITY-ERROR-T01.** Unknown protocol does not map to implicit compatibility.

## Proposed decision port

Preserve unsupported versions before dispatch. Map a transport failure after sending a mutation without a confirmed receipt to Unknown. Expose stable codes and safe correlation only.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the unknown predicate. Run the full scenario separately against the owning adapter.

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
    fn map_fault(
        &mut self,
        observed: Failure,
        dispatched: bool,
        mutating: bool,
        confirmed: bool,
    ) -> Result<Failure, Failure>;
}

#[test]
fn unknown_boundary() {
    let check = |sent: bool, confirmed: bool| sent && !confirmed;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

Unknown major yields UnsupportedVersion. A lost mutation reply becomes Unknown without raw peer or request text.
