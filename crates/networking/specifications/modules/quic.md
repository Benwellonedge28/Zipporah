# Qualified QUIC connection

**ZIP-NETWORKING-QUIC-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/quic.rs`

## Required implementation behavior

Require compatible peer identity, approved transport parameters and stream counts, and disable unsafe replay-prone use for mutating actions.

## Acceptance

**ZIP-NETWORKING-QUIC-T01.** Replay-sensitive operation cannot be sent before qualified connection establishment.

## Proposed decision port

Validate peer and negotiated parameters. Require establishment for mutations and explicit replay safety for any early read. Increment the admitted stream count atomically under both peer and local caps.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the quic predicate. Run the full scenario separately against the owning adapter.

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
    NetworkDenied,
    EndpointChanged,
    TlsFailure,
    Timeout,
    Offline,
    ResolutionFailed,
    Truncated,
    RateLimited,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn admit_stream(
        &mut self,
        peer: Id,
        established: bool,
        early: bool,
        mutation: bool,
        opened: u32,
        cap: u32,
    ) -> Result<u32, Failure>;
}

#[test]
fn quic_boundary() {
    let check = |mutation: bool, established: bool| !mutation || established;
    assert!(check(false, true));
    assert!(!check(true, false));
}
```

## Service fixture

Early mutation with opened 0 gives NetworkDenied and zero writes. Established safe stream at cap gives Limit.
