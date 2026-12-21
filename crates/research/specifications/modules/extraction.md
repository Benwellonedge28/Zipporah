# Traceable source extraction

**ZIP-RESEARCH-EXTRACTION-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/extraction.rs`

## Required implementation behavior

Extract approved excerpts and structured claims with source spans/version, mark uncertain interpretation and validate limits.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ExtractionDecision { fn span(&self, source: Key, start: u64, end: u64, size: u64, excerpt_left: u64) -> core::result::Result<u64, Fault>; }`

Check a nonempty half-open byte range against the pinned source length and text boundaries. Deduct the full excerpt length before decoding, even on a repeated span. Return remaining allowance. An interpretation stays provisional.

## Acceptance

**ZIP-RESEARCH-EXTRACTION-T01.** Malformed range cannot support citation.

On size 20 reject [18,22) as Invalid. With 8 bytes left, [10,15) leaves 3.

Isolated predicate example for this fixture

```rust
#[test]
fn extraction_case() {
    let span = |a: u64, b: u64| {
        if a < b && b <= 20 {
            8u64.checked_sub(b - a)
        } else {
            None
        }
    };
    assert_eq!(span(18, 22), None);
    assert_eq!(span(10, 15), Some(3));
}
```
