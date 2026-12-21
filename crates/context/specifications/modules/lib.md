# Context construction boundary

**ZIP-CONTEXT-LIB-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/lib.rs`

## Required implementation behavior

Export authorized requests, immutable bundles and provenance; inject tokenizer and repository reads. Linking cannot fetch context.

## Decision contract

Implement `fn validate_bundle(&mut self, bundle: &Bundle) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check version, required classes, canonical order and declared lengths in memory. Leave repository verification to the bound reader. A successful shape check issues no grant.

## Acceptance

**ZIP-CONTEXT-LIB-T01.** A client can validate DTOs without opening a repository.

Use a reader that fails on access and a well-formed local bundle. Expect success with zero reads, then Invalid for version 2.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate_bundle() {
    let valid = |version| version == 1;
    assert!(!valid(2));
}
```
