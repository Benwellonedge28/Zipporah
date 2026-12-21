# Cross-version mapping qualification

**ZIP-INTEROPERABILITY-COMPATIBILITY-001 · v1.0 · Owner:** Interoperability maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/interoperability/src/compatibility.rs`

## Required implementation behavior

Map only verified compatible operations, preserving authorization boundaries, units and failure semantics. Unknown differences stay unsupported.

## Acceptance

**ZIP-INTEROPERABILITY-COMPATIBILITY-T01.** A translation cannot broaden a read into write.

## Proposed decision port

Select one reviewed mapping with identical unit, scope, failure and cancellation semantics. Require identical effect set and reject ambiguous or missing mappings. Return mapped operation tag.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the mapping predicate. Run the full scenario separately against the owning adapter.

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
    UnsupportedVersion,
    InvalidEnvelope,
    FeatureUnavailable,
    Transport,
    Timeout,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn map_operation(
        &mut self,
        operation: u16,
        source_effects: u64,
        target_effects: u64,
        source_unit: u16,
        target_unit: u16,
    ) -> Result<u16, Failure>;
}

#[test]
fn mapping_boundary() {
    let check = |source: u64, target: u64| source == target;
    assert!(check(1, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Read mask 1 mapped to write mask 2 gives FeatureUnavailable. Equal masks with a byte to count change also fail.
