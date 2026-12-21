# Version and capability negotiation

**ZIP-PLUGINS-COMPATIBILITY-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/compatibility.rs`

## Required implementation behavior

Require exact qualified host/plugin contract and expected imports, data, isolation and resource capability. Unknown major or unknown port rejects.

## Acceptance

**ZIP-PLUGINS-COMPATIBILITY-T01.** Matching vendor name cannot bypass interface mismatch.

## Proposed decision port

Require exact qualified interface major, declared port schemas, compatible effects and isolation resources. Reject unsupported mandatory imports.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the interface predicate. Run the full scenario separately against the owning adapter.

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
    fn check_interface(
        &mut self,
        host: u16,
        guest: u16,
        imports: u64,
        available: u64,
    ) -> Result<u16, Failure>;
}

#[test]
fn interface_boundary() {
    let check = |host: u64, guest: u64| host == guest;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Host 1 and guest 2 gives Unsupported despite same vendor.
