# MCP integration boundary

**ZIP-INTEROPERABILITY-MCP-MOD-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/mod.rs`

## Required implementation behavior

Expose qualified client/server, tool/resource mapping and security policy by negotiated versions. Discovery cannot create grants.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-MOD-T01.** Imported MCP descriptor is not authorization.

## Proposed decision port

Require a negotiated MCP session. Intersect advertised, compatible and granted features for discovery. Treat output as metadata only and reauthorize every invocation.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the session predicate. Run the full scenario separately against the owning adapter.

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
    fn describe_session(
        &mut self,
        session: Id,
        advertised: u64,
        qualified: u64,
        granted: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn session_boundary() {
    let check = |advertised: bool, granted: bool| advertised && granted;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Advertised 7, qualified 3 and granted 1 yields 1. No grant yields empty metadata and no tool execution.
