# Provenance-preserving summaries

**ZIP-CONTEXT-SUMMARIZATION-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/summarization.rs`

## Required implementation behavior

Create summary with exact input refs and transformation metadata. Mark uncertainty and do not promote summaries to verified citations.

## Decision contract

Implement `fn summarize(&mut self, inputs: &[Item], transform: Key, output: &Item) -> Result<Item, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require optional sources and an approved transform revision. Bind output to ordered source references and transformation digest. Set derived trust and disallow treating it as primary evidence.

## Acceptance

**ZIP-CONTEXT-SUMMARIZATION-T01.** A fabricated summary assertion cannot become observed evidence.

Fabricate claim C over A and B. Expect a derived item referencing both inputs and Invalid when requested as verified evidence.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_summarize() {
    let evidence = |derived: bool, verified: bool| !derived && verified;
    assert!(!evidence(true, true));
}
```
