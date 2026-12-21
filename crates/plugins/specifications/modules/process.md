# Isolated process plugin adapter

**ZIP-PLUGINS-PROCESS-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/process.rs`

## Required implementation behavior

Use approved executable identity and typed arguments under qualified sandbox. Process is isolated from parent secrets and arbitrary files.

## Acceptance

**ZIP-PLUGINS-PROCESS-T01.** Plugin exit does not imply descendant cleanup.

## Proposed decision port

Launch only qualified immutable executable with typed arguments, empty inherited environment and isolated handles. Release lease only after exit and verified empty descendant set.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the cleanup predicate. Run the full scenario separately against the owning adapter.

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
    fn settle(
        &mut self,
        executable: Hash,
        scope: Id,
        exited: bool,
        descendants: u32,
    ) -> Result<bool, Failure>;
}

#[test]
fn cleanup_boundary() {
    let check = |exited: bool, descendants: u64| exited && descendants == 0;
    assert!(check(true, 0));
    assert!(!check(true, 1));
}
```

## Service fixture

Leader exited with one descendant yields false and retained lease.
