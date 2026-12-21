# Indexed source record

**ZIP-SEARCH-DOCUMENT-001 · v1.0 · Owner:** Search maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/search/src/document.rs`

## Required implementation behavior

Record stable source ID, pinned bytes/digest, access policy and extractor version. Separate snippet from trusted source.

## Decision contract

Implement `fn snippet(&mut self, document: &Document, source: &[u8], span: Span) -> Result<Vec<u8>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Check access, expiry, extractor binding and immutable source digest before validating a half-open UTF-8 span. Copy only approved bytes and retain the source citation.

## Acceptance

**ZIP-SEARCH-DOCUMENT-T01.** Mismatched digest or revoked scope blocks snippet display.

Change the source after indexing. Require StaleIndex. Revoke access too and require ScopeDenied before checking bytes.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_snippet() {
    let release = |allowed: bool, digest_ok: bool| allowed && digest_ok;
    assert!(!release(true, false));
}
```
