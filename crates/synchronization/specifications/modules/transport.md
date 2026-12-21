# Scoped transfer adapter

**ZIP-SYNCHRONIZATION-TRANSPORT-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/transport.rs`

## Required implementation behavior

Negotiate qualified peer, origin and stream limits before send. Resume only with compatible cursor/manifest and live scope.

## Acceptance

**ZIP-SYNCHRONIZATION-TRANSPORT-T01.** Connection loss before final chunk leaves artifact unpromoted.

## Proposed decision port

Authenticate channel, negotiated stream limits and cursor. Bind a resume offset only to matching manifest and verified prefix. Return safe byte offset. Discard incompatible staging under retention policy before restarting.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the resume predicate. Run the full scenario separately against the owning adapter.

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
    fn open_resume(
        &mut self,
        peer: Id,
        manifest: Hash,
        generation: u64,
        applied: u64,
        staged_bytes: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn resume_boundary() {
    let check = |manifest: u64, pinned: u64| manifest == pinned;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Drop after 2 of 3 verified chunks of 4 bytes. Resume matching manifest at 8. Changed manifest cannot reuse that offset.
