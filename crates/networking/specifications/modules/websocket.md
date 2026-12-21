# Scoped WebSocket stream

**ZIP-NETWORKING-WEBSOCKET-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/websocket.rs`

## Required implementation behavior

Authorize handshake and verify negotiated subprotocol; bound frames, message buffers and reconnects. Revocation closes admission to new sends.

## Acceptance

**ZIP-NETWORKING-WEBSOCKET-T01.** Oversize message terminates or rejects according to approved policy without unbounded growth.

## Proposed decision port

Verify handshake origin and subprotocol, then validate frame order and decoded length before each append. Charge cumulative message bytes across fragments. Return total length and expose only on the final frame. Close and release on failure.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the frames predicate. Run the full scenario separately against the owning adapter.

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
    fn extend_message(
        &mut self,
        protocol: u16,
        buffered_bytes: u64,
        fragment_bytes: u64,
        final_frame: bool,
    ) -> Result<u64, Failure>;
}

#[test]
fn frames_boundary() {
    let check = |buffered: u64, incoming: u64, cap: u64| {
        buffered.checked_add(incoming).is_some_and(|n| n <= cap)
    };
    assert!(check(1, 2, 3));
    assert!(!check(1, 3, 2));
}
```

## Service fixture

With 8 bytes admitted, fragments 5 then 4 yield Limit before second append. No message delivered.
