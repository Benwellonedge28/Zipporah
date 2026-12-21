# Lexical pipeline boundary

**ZIP-SEARCH-LEXICAL-MOD-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/lexical/mod.rs`

## Required implementation behavior

Use qualified tokenizer, postings and ranker versions under scoped storage. Unsupported language features remain explicit.

## Decision contract

Implement `fn analyzer(&mut self, tokenizer: Key, ranker: Key, manifest: &Manifest) -> Result<Key, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Compare tokenizer and ranker versions with the analyzer registry and pinned manifest. Refuse incompatible exact mode before reading any posting.

## Acceptance

**ZIP-SEARCH-LEXICAL-MOD-T01.** Unqualified tokenizer never claims exact rank compatibility.

Open an index built with tokenizer T1 under T2. Require StaleIndex and zero posting scans.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_analyzer() {
    let analyzer = |t| t == "T1";
    assert!(!analyzer("T2"));
}
```
