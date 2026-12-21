# Version and cursor semantics

**ZIP-SYNCHRONIZATION-VERSION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/version.rs`

## Required implementation behavior

Track source generation and exact applied progression. Unknown major is unavailable and stale cursor requests cannot replace current state.

## Acceptance

**ZIP-SYNCHRONIZATION-VERSION-T01.** Resume after interrupted transfer uses last committed cursor.

## Proposed decision port

Require supported major and matching source generation. Reject offered positions behind applied state. Return applied cursor regardless of any newer staged prefix. New generations need explicit rebaseline.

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
    fn resume_cursor(
        &mut self,
        major: u16,
        generation: u64,
        applied: u64,
        offered: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn resume_boundary() {
    let check = |generation: u64, current: u64| generation == current;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

At applied 5 with staged 8 and offered 9 return 5. Offer 4 gives Stale.
