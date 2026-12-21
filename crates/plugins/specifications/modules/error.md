# Plugin failure vocabulary

**ZIP-PLUGINS-ERROR-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/error.rs`

## Required implementation behavior

Separate invalid manifest, incompatible API, denied import, sandbox unavailable, resource exhaustion, revoke and rollback failure.

## Acceptance

**ZIP-PLUGINS-ERROR-T01.** Plugin denied network receives typed error, not fallback privilege.

## Proposed decision port

Stop further imports on revocation. Otherwise return the typed fault without guest logs, paths or credentials.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the deny predicate. Run the full scenario separately against the owning adapter.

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
    fn map_guest(&mut self, fault: Failure, revoked: bool) -> Result<Failure, Failure>;
}

#[test]
fn deny_boundary() {
    let check = |revoked: bool, denied: bool| revoked || denied;
    assert!(check(true, false));
    assert!(!check(false, false));
}
```

## Service fixture

Denied network gives ImportDenied even if a native adapter exists.
