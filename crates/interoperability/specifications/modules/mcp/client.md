# Scoped MCP client

**ZIP-INTEROPERABILITY-MCP-CLIENT-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/client.rs`

## Required implementation behavior

Negotiate exact server identity/version and capabilities, use bounded requests and validate typed response. Separate discovery and effects.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-CLIENT-T01.** A tool changed after negotiation cannot be invoked under stale digest.

## Proposed decision port

Match negotiated server identity, protocol version and exact tool schema before allocating a bounded request ID. Validate response identity, size and schema separately on receipt.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the tool predicate. Run the full scenario separately against the owning adapter.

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
    fn prepare_call(
        &mut self,
        server: Id,
        session: Id,
        tool: Id,
        pinned: Hash,
        current: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn tool_boundary() {
    let check = |current: u64, pinned: u64| current == pinned;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Tool digest B replacing pinned A gives Stale with no send. A response for an unrelated request gives InvalidEnvelope.
