# Immutable source descriptor

**ZIP-RESEARCH-SOURCE-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/source.rs`

## Required implementation behavior

Pin canonical source ID, version/date, medium, author or origin and data class, separating known digest and unverified metadata.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait SourceDecision { fn pin(&self, origin: Key, revision: Key, expected: Option<Key>, observed: Key) -> core::result::Result<Key, Fault>; }`

Resolve the origin record including author, medium, classification and date. Compare the observed byte digest with any prior pin. Return observed only on agreement or first observation. Keep earlier citations immutable.

## Acceptance

**ZIP-RESEARCH-SOURCE-T01.** Changed source bytes invalidate exact earlier citation.

Present B under revision R pinned to A. Expect IntegrityMismatch. Repeating A returns A.

Isolated predicate example for this fixture

```rust
#[test]
fn source_case() {
    let pin = |expected: Option<u8>, actual| expected.is_none_or(|x| x == actual);
    assert!(!pin(Some(1), 2));
}
```
