# Research observation lineage

**ZIP-RESEARCH-PROVENANCE-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/provenance.rs`

## Required implementation behavior

Record source identity, retrieval transform, date, scope, digest and qualification. Revalidation follows source version.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvenanceDecision { fn trace(&self, origin: Key, retrieved_ms: u64, original: Key, transforms: &[Key]) -> core::result::Result<(Key,Option<Key>), Fault>; }`

Use UTC epoch milliseconds for retrieval time. Validate the ordered transform chain from the immutable original and return original plus last derivative if any. Keep origin and access class attached to the source record.

## Acceptance

**ZIP-RESEARCH-PROVENANCE-T01.** Generated summary cannot become provenance of external source.

For original A and summary B return (A,Some(B)). A request to cite B as the original fails digest verification.

Isolated predicate example for this fixture

```rust
#[test]
fn provenance_case() {
    let chain = ["A", "B"];
    assert_eq!((chain.first(), chain.last()), (Some(&"A"), Some(&"B")));
}
```
