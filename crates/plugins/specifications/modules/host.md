# Scoped host capability bridge

**ZIP-PLUGINS-HOST-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/host.rs`

## Required implementation behavior

Validate each import/operation and payload, enforce exact grant and lease, record outcome and suppress secret leakage.

## Acceptance

**ZIP-PLUGINS-HOST-T01.** Host import with changed actor or epoch fails.

## Proposed decision port

Match current instance actor and epoch before resolving exact declared import and validating input. Bind one intent before executing. Return verified receipt ID.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the epoch predicate. Run the full scenario separately against the owning adapter.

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
    fn check_call(
        &mut self,
        actor: Id,
        epoch: u64,
        import: u16,
        payload: Hash,
    ) -> Result<Id, Failure>;
}

#[test]
fn epoch_boundary() {
    let check = |current: u64, presented: u64| current == presented;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Epoch 4 after revocation at 5 gives PluginRevoked and zero host effects.
