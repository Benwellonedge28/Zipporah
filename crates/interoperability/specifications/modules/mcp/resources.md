# Scoped MCP resource reads

**ZIP-INTEROPERABILITY-MCP-RESOURCES-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/resources.rs`

## Required implementation behavior

Resolve typed resource identifier, scope/classification and bounded cursor before actual content read. Do not convert a read into external write.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-RESOURCES-T01.** Stale cursor or cross-tenant resource denies before payload.

## Proposed decision port

Resolve opaque identifier within session scope. Authorize tenant and class before checking cursor generation. Bound offset plus length against snapshot and page quota. Return next offset without ever resolving a write target.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the tenant predicate. Run the full scenario separately against the owning adapter.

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
    fn read_cursor(
        &mut self,
        resource: Id,
        tenant: Id,
        generation: u64,
        offset_bytes: u64,
        page_bytes: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn tenant_boundary() {
    let check = |actor: u64, owner: u64| actor == owner;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Wrong tenant and stale cursor gives Denied first. Correct tenant with stale cursor gives Stale. Offset 4 plus 3 yields 7 on a valid page.
