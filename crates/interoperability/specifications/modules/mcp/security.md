# MCP authorization and egress

**ZIP-INTEROPERABILITY-MCP-SECURITY-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/mcp/security.rs`

## Required implementation behavior

Require exact actor, target, operation, destination and budget authority. Ignore content-derived privilege claims and redact sensitive diagnostics.

## Acceptance

**ZIP-INTEROPERABILITY-MCP-SECURITY-T01.** A server resource cannot self-authorize escalation.

## Proposed decision port

Compare every requested dimension to the authenticated grant and current policy, including remaining budget. Return the permit reference only after the authority check. Ignore all claims carried inside resource content.

Apply the [component rules](../../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the scope predicate. Run the full scenario separately against the owning adapter.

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
    fn check_effect(
        &mut self,
        actor: Id,
        target: Id,
        operation: u16,
        destination: Id,
        bytes: u64,
        grant: Id,
    ) -> Result<Id, Failure>;
}

#[test]
fn scope_boundary() {
    let check = |requested: u64, allowed: u64| requested & allowed == requested;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

A resource claiming an admin role with a read-only actor requesting write gives Denied and no new permit.
