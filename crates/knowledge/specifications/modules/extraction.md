# Evidence-linked fact candidates

**ZIP-KNOWLEDGE-EXTRACTION-001 · v1.0 · Owner:** Knowledge maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/knowledge/src/extraction.rs`

## Required implementation behavior

Extract entities/relationships from approved source revision and record exact locations and confidence. Mark model observations unverified until corroborated.

## Decision contract

Implement `fn extract(&mut self, source: Key, rule: Key, observations: &[Fact]) -> Result<Vec<Fact>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Verify source bytes, extractor revision and every span. Sort by source position and fact key. Keep model output as candidate until an independent source supports the same tuple.

## Acceptance

**ZIP-KNOWLEDGE-EXTRACTION-T01.** Unsupported claim cannot be promoted as observed edge.

Use one parser observation and one uncorroborated model claim. Require exactly one observed fact.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_extract() {
    let facts = [("parser", true), ("model", false)];
    assert_eq!(facts.iter().filter(|x| x.1).count(), 1);
}
```
