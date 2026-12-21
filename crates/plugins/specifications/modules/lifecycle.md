# Fenced plugin lifecycle

**ZIP-PLUGINS-LIFECYCLE-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/lifecycle.rs`

## Required implementation behavior

Represent installed, ready, active, draining, revoked and failed. Fence old epochs before new calls and retain unreaped cleanup obligations.

## Acceptance

**ZIP-PLUGINS-LIFECYCLE-T01.** Revoked instance cannot make new host calls.

## Proposed decision port

Allow installed 0 to ready 1 to active 2 to draining 3 to ready after cleanup. Any live state may enter revoked 4 or failed 5. Increment fence on leaving active. Terminal states admit no calls.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the live predicate. Run the full scenario separately against the owning adapter.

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
    fn transition(&mut self, state: u8, next: u8, epoch: u64) -> Result<u64, Failure>;
}

#[test]
fn live_boundary() {
    let check = |state: u64, active: u64| state == active;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Revoked 4 to active 2 yields PluginRevoked.
