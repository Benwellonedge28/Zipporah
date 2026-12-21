# Reviewed plugin update and rollback

**ZIP-PLUGINS-UPDATES-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/updates.rs`

## Required implementation behavior

Stage candidate, verify compatibility/signature and scope, activate with revision guard and retain compatible approved prior version.

## Acceptance

**ZIP-PLUGINS-UPDATES-T01.** Failed update preserves active qualified version and evidence.

## Proposed decision port

Stage and qualify candidate before switching. On failed health check preserve approved prior or restore with a fresh fence and current authority. If prior is incompatible disable and report RollbackFailed.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the rollback predicate. Run the full scenario separately against the owning adapter.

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
    fn select_generation(
        &mut self,
        prior: Hash,
        candidate: Hash,
        expected: u64,
        healthy: bool,
    ) -> Result<Hash, Failure>;
}

#[test]
fn rollback_boundary() {
    let check = |failed: bool, prior_approved: bool| failed && prior_approved;
    assert!(check(true, true));
    assert!(!check(true, false));
}
```

## Service fixture

A prior A and failing B leaves A selected when still approved.
