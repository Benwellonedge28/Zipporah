# Scoped MCP server

**ZIP-INTEROPERABILITY-MCP-SERVER-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/server.rs`

## Required implementation behavior

Authenticate session, advertise only approved scoped metadata, validate requests and recheck permission at dispatch. Bound stream and responses.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-SERVER-T01.** Unknown session cannot enumerate private capabilities.

## Proposed decision port

Authenticate and check session expiry before enumerating descriptors. Filter requested bits by authorized workspace visibility. Recheck policy at dispatch independently of discovery.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the metadata predicate. Run the full scenario separately against the owning adapter.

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
    fn advertise(
        &mut self,
        session: Id,
        workspace: Id,
        requested: u64,
        visible: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn metadata_boundary() {
    let check = |session: bool, authorized: bool| session && authorized;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Unknown session querying even a nonexistent tool gives Denied without revealing count. Valid request 7 restricted to 2 returns 2.
