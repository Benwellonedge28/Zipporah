# Plugin lifecycle facade

**ZIP-PLUGINS-LIB-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/lib.rs`

## Required implementation behavior

Expose approved manifests, registry and scoped host ports. No unrestricted native dynamic loading or marketplace startup.

## Acceptance

**ZIP-PLUGINS-LIB-T01.** Linked library activates no plugin.

## Proposed decision port

Intersect compiled adapters with isolated backends and strip native loading. No registry mutation or browsing on import.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the adapter predicate. Run the full scenario separately against the owning adapter.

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
    fn describe(&mut self, compiled: u32, isolated: u32) -> Result<u32, Failure>;
}

#[test]
fn adapter_boundary() {
    let check = |compiled: bool, isolated: bool| compiled && isolated;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

Wasm mask 1 with no isolation gives 0 and no starts.
