# Versioned scoped plugin grants

**ZIP-PLUGINS-PERMISSIONS-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/permissions.rs`

## Required implementation behavior

Intersect configured imports with owner grant and policy, revalidate each platform effect. Capability declaration does not grant execution scope.

## Acceptance

**ZIP-PLUGINS-PERMISSIONS-T01.** Read-only plug-in cannot request writes through host bridge.

## Proposed decision port

Intersect all three masks and deny any request outside the intersection before host dispatch. Return exact requested subset.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the permission predicate. Run the full scenario separately against the owning adapter.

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
    InvalidSignature,
    ImportDenied,
    FuelExhausted,
    PluginRevoked,
    SandboxUnavailable,
    RollbackFailed,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn authorize(
        &mut self,
        requested: u64,
        configured: u64,
        owner: u64,
        policy: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn permission_boundary() {
    let check = |requested: u64, granted: u64| requested & granted == requested;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Write bit 2 requested under read mask 1 yields ImportDenied.
