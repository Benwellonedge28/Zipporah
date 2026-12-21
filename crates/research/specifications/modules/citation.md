# Immutable citation construction

**ZIP-RESEARCH-CITATION-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/citation.rs`

## Required implementation behavior

Bind observed URL/path, source revision, evidence span and retrieval status without leaking private data. Require actual retrieved evidence for direct citation.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CitationDecision { fn cite(&self, source: Key, observed: Option<Key>, expected: Key, span_ok: bool) -> core::result::Result<Key, Fault>; }`

Require actual successful retrieval, compare bytes to the pinned digest and validate the span against that version. Return the source key for the scoped pinpoint only. Refuse stale or dead evidence.

## Acceptance

**ZIP-RESEARCH-CITATION-T01.** Dead link or wrong digest flagged and not treated as verified.

Dead source None returns SourceUnavailable. A different observed digest returns IntegrityMismatch. A matching digest with an invalid span returns Invalid.

Isolated predicate example for this fixture

```rust
#[test]
fn citation_case() {
    let cite = |seen: Option<u8>| seen == Some(1);
    assert!(!cite(None) && !cite(Some(2)) && cite(Some(1)));
}
```
