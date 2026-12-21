# Mandatory plugin containment

**ZIP-PLUGINS-SANDBOX-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/sandbox.rs`

## Required implementation behavior

Apply qualified filesystem, network, process, memory/fuel and host-import restrictions before start. Unavailable control denies.

## Acceptance

**ZIP-PLUGINS-SANDBOX-T01.** Missing required sandbox prevents plugin execution.

## Proposed decision port

Require all filesystem, process, network, memory and host restrictions before startup. Return verified lease ID and reject partial enforcement.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the sandbox predicate. Run the full scenario separately against the owning adapter.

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
    fn qualify(&mut self, required: u64, enforced: u64, lease: Id) -> Result<Id, Failure>;
}

#[test]
fn sandbox_boundary() {
    let check = |required: u64, enforced: u64| required & enforced == required;
    assert!(check(1, 3));
    assert!(!check(1, 2));
}
```

## Service fixture

Required mask 7 and enforced 3 gives SandboxUnavailable.
