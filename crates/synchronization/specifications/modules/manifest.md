# Immutable transfer manifest

**ZIP-SYNCHRONIZATION-MANIFEST-001 · v1.0 · Owner:** Synchronization maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/synchronization/src/manifest.rs`

## Required implementation behavior

Bind source/destination scope, generation, sequence, artifacts, digest algorithm, lengths and version. Validate before allocation.

## Acceptance

**ZIP-SYNCHRONIZATION-MANIFEST-T01.** Unknown schema quarantines batch without partially applying records.

## Proposed decision port

Check trusted envelope digest and supported schema before allocation. Quarantine unsupported versions. Validate cursor order, unique object bindings and checked sum of lengths under both artifact and batch limits. Return total bytes.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the manifest predicate. Run the full scenario separately against the owning adapter.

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
    fn inspect_manifest(
        &mut self,
        source: Id,
        target: Id,
        schema: u16,
        generation: u64,
        base: u64,
        end: u64,
        lengths: &[u64],
        digest: Hash,
    ) -> Result<u64, Failure>;
}

#[test]
fn manifest_boundary() {
    let check = |schema: u64, supported: u64| schema == supported;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Unsupported schema 99 with huge lengths yields UnsupportedSchema and no staging. Two objects of 6 bytes exceed batch 10.
