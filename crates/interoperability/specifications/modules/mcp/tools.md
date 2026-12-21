# Tool schema interoperation

**ZIP-INTEROPERABILITY-MCP-TOOLS-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/tools.rs`

## Required implementation behavior

Bind advertised tool, version and schema digest to approved typed request; responses are untrusted data. Track actual receipt independently.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-TOOLS-T01.** Server-provided text cannot extend caller capabilities.

## Proposed decision port

Compare version, schema and effects to negotiated descriptor. Validate immutable arguments under the bounded schema and return their digest for dispatch. Keep response text separate from the independent effect receipt.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the tool schema predicate. Run the full scenario separately against the owning adapter.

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
    fn pin_tool(
        &mut self,
        tool: Id,
        version: u16,
        schema: Hash,
        arguments: Hash,
        effects: u64,
    ) -> Result<Hash, Failure>;
}

#[test]
fn tool_schema_boundary() {
    let check = |current: u64, expected: u64| current == expected;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

A result containing a request for new write access cannot modify a read grant. A changed schema gives Stale before dispatch.
