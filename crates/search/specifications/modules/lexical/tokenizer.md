# Deterministic lexical tokens

**ZIP-SEARCH-LEXICAL-TOKENIZER-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/lexical/tokenizer.rs`

## Required implementation behavior

Normalize under pinned rules, retain bounded source offsets and reject invalid ranges. Preserve original bytes for citations.

## Decision contract

Implement `fn tokenize(&mut self, source: &[u8], analyzer: Key) -> Result<Vec<Token>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

For the literal profile validate UTF-8, split only on ASCII whitespace, lowercase ASCII letters and retain original byte ranges. Do not normalize non-ASCII scalars. Bound token count and byte copies.

## Acceptance

**ZIP-SEARCH-LEXICAL-TOKENIZER-T01.** Replaying same Unicode fixture gives identical tokens and valid offsets.

Replay É A twice. Expect É at [0,2) and a at [3,4) each time. Invalid UTF-8 yields Invalid.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_tokenize() {
    let s = "É A";
    assert_eq!(&s[0..2], "É");
    assert_eq!(s[3..4].to_ascii_lowercase(), "a");
}
```
