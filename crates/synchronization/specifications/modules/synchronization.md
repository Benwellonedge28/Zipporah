# Staged synchronization workflow

**ZIP-SYNCHRONIZATION-SYNCHRONIZATION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/synchronization.rs`

## Required implementation behavior

Plan from approved manifest and cursor, stage bounded changes, verify all artifacts/conflicts, commit exact revision then acknowledge.

## Acceptance

**ZIP-SYNCHRONIZATION-SYNCHRONIZATION-T01.** Acknowledgment loss causes exact duplicate detection rather than repeated mutation.

## Proposed decision port

Check live scope before looking up a matching intent. On a miss require exact applied base, contiguous progression and complete verified objects. Commit via checkpoint and return committed cursor. Matching replay returns original cursor.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the apply predicate. Run the full scenario separately against the owning adapter.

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
    ReplicaDenied,
    IntegrityMismatch,
    UnsupportedSchema,
    Interrupted,
    QueueFull,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn apply_verified(
        &mut self,
        peer: Id,
        manifest: Hash,
        base: u64,
        end: u64,
        intent: Id,
    ) -> Result<u64, Failure>;
}

#[test]
fn apply_boundary() {
    let check = |seen: bool, complete: bool| !seen && complete;
    assert!(check(false, true));
    assert!(!check(true, false));
}
```

## Service fixture

Apply 4 through 7, lose acknowledgment and repeat with same intent. Cursor 7 and one application. Changed manifest under the intent gives Conflict.
