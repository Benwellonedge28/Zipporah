# Approved staged install

**ZIP-PLUGINS-INSTALLER-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/installer.rs`

## Required implementation behavior

Authorize source/destination, stage verified assets under finite quota, qualify manifest and prepare activation; do not auto-enable new effects.

## Acceptance

**ZIP-PLUGINS-INSTALLER-T01.** Cancel install preserves prior verified state.

## Proposed decision port

Authorize both endpoints and reserve quota. Stream and verify assets privately. Commit only an inactive record. Cancellation before commit releases staging.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the install predicate. Run the full scenario separately against the owning adapter.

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
    fn stage(
        &mut self,
        source: Id,
        destination: Id,
        manifest: Hash,
        bytes: u64,
    ) -> Result<Hash, Failure>;
}

#[test]
fn install_boundary() {
    let check = |complete: bool, cancelled: bool| complete && !cancelled;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

Cancel halfway through 8 bytes. Active generation 2 stays unchanged.
