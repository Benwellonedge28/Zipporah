# Versioned plugin registry

**ZIP-PLUGINS-REGISTRY-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/registry.rs`

## Required implementation behavior

Index reviewed revisions under exact scope; compare-and-swap activation pointer and bounded registry quotas.

## Acceptance

**ZIP-PLUGINS-REGISTRY-T01.** Conflicting plugin version cannot shadow current active version.

## Proposed decision port

Check registry quotas and verified inactive record, then compare active revision and commit pointer plus fence and receipt together. Return new revision.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the swap predicate. Run the full scenario separately against the owning adapter.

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
    fn activate(&mut self, plugin: Id, expected: u64, candidate: Hash) -> Result<u64, Failure>;
}

#[test]
fn swap_boundary() {
    let check = |expected: u64, current: u64| expected == current;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Two contenders expecting 6 yield one revision 7 and one Stale.
