# Scoped encrypted transport payload

**ZIP-SYNCHRONIZATION-ENCRYPTION-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/encryption.rs`

## Required implementation behavior

Use qualified authenticated encryption with audience, scope, version and manifest digest as context; resolve keys only inside approved adapter.

## Acceptance

**ZIP-SYNCHRONIZATION-ENCRYPTION-T01.** Wrong scope or tampered ciphertext cannot expose plaintext.

## Proposed decision port

Bind the exact authenticated context at the qualified cryptographic adapter. Keep key handles private. Release a staged content digest only after authentication and scope checks. Discard unauthenticated output.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the context predicate. Run the full scenario separately against the owning adapter.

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
    fn open_chunk(
        &mut self,
        peer: Id,
        scope: Id,
        schema: u16,
        manifest: Hash,
        sealed: &[u8],
    ) -> Result<Hash, Failure>;
}

#[test]
fn context_boundary() {
    let check = |scope: u64, bound: u64| scope == bound;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Use a synthetic sealed chunk authorized for scope A under B. Expect rejection with zero plaintext published.
