# Immutable plugin identity

**ZIP-PLUGINS-PLUGIN-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/plugin.rs`

## Required implementation behavior

Bind ID, vendor, version, artifact digest and qualified adapter. Runtime instance authority remains separately scoped.

## Acceptance

**ZIP-PLUGINS-PLUGIN-T01.** Same name with different artifact cannot replace approved instance.

## Proposed decision port

Resolve exact reviewed tuple including adapter. Reject changed digest under existing version and preserve active instance identity.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the digest predicate. Run the full scenario separately against the owning adapter.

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
    fn bind_package(
        &mut self,
        plugin: Id,
        vendor: Id,
        version: u32,
        digest: Hash,
    ) -> Result<Hash, Failure>;
}

#[test]
fn digest_boundary() {
    let check = |current: u64, approved: u64| current == approved;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Same vendor and version with replacement digest gives Conflict.
