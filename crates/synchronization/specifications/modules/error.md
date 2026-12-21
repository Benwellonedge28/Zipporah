# Sync operation outcomes

**ZIP-SYNCHRONIZATION-ERROR-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/error.rs`

## Required implementation behavior

Distinguish incompatibility, denied peer, divergent revision, bad digest, queue full, interrupted transfer and unresolved write.

## Acceptance

**ZIP-SYNCHRONIZATION-ERROR-T01.** A conflicting replica never returns synchronized success.

## Proposed decision port

Prefer an explicit divergent state over success. An unacknowledged write with uncertain visibility remains Unknown until receipt lookup. Distinguish interruption during staging from uncertainty at commit.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the success predicate. Run the full scenario separately against the owning adapter.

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
    fn classify(
        &mut self,
        observed: Failure,
        applied: bool,
        acknowledged: bool,
        divergent: bool,
    ) -> Result<Failure, Failure>;
}

#[test]
fn success_boundary() {
    let check = |applied: bool, divergent: bool| applied && !divergent;
    assert!(check(true, false));
    assert!(!check(false, true));
}
```

## Service fixture

Divergence despite receipt yields Conflict. Drop before any apply gives Interrupted. Drop with uncertain commit gives Unknown.
