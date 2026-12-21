# Qualified MCP transport

**ZIP-INTEROPERABILITY-MCP-TRANSPORT-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/transport.rs`

## Required implementation behavior

Bind origin or explicit local channel, session and deadlines, enforce admitted bytes and handle unknown effects separately.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-TRANSPORT-T01.** Disconnect after mutation does not trigger blind retry.

## Proposed decision port

Bind an authorized origin or local handle before sending. Meter each frame against deadline and session quota. On disconnect return matched confirmed receipt, None for unsent work or Unknown for possible mutation. Reads without reply yield Transport.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the retry predicate. Run the full scenario separately against the owning adapter.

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
    fn classify_close(
        &mut self,
        channel: Id,
        session: Id,
        sent_bytes: u64,
        mutating: bool,
        receipt: Option<Id>,
    ) -> Result<Option<Id>, Failure>;
}

#[test]
fn retry_boundary() {
    let check = |sent: bool, confirmed: bool| !sent && !confirmed;
    assert!(check(false, false));
    assert!(!check(true, false));
}
```

## Service fixture

Drop after one mutation byte without receipt. Expect Unknown, zero automatic retries. Before any send return None.
