# Qualified documentation source adapter

**ZIP-RESEARCH-PROVIDERS-DOCUMENTATION-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/documentation.rs`

## Required implementation behavior

Pin product/version and approved origin, classify version/anchor and retrieve only under current scope.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersDocumentationDecision { fn release(&self, origin: Key, requested: Key, observed: Option<Key>, anchor_found: bool) -> core::result::Result<Finding, Fault>; }`

Resolve the approved product origin and compare exact release keys. Require an observed anchor on that release for a scoped source claim. Otherwise return Unknown.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-DOCUMENTATION-T01.** Unversioned page is not presented as exact release evidence.

A floating latest URL with no observed release and a matching heading yields Unknown.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_documentation_case() {
    let exact = |version: Option<u8>, anchor: bool| version == Some(1) && anchor;
    assert!(!exact(None, true));
}
```
