# Qualified academic evidence adapter

**ZIP-RESEARCH-PROVIDERS-ACADEMIC-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/providers/academic.rs`

## Required implementation behavior

Track paper version and metadata, distinguish abstract and inspected full text, respect approved access and excerpt bounds.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersAcademicDecision { fn coverage(&self, paper: Key, version: Key, full_text: bool, requires_body: bool) -> core::result::Result<Finding, Fault>; }`

Match publication revision and access scope. Restrict observation to inspected content. A body claim with abstract-only access yields Unknown. Other inspected passages support Claimed pending qualification.

## Acceptance

**ZIP-RESEARCH-PROVIDERS-ACADEMIC-T01.** Abstract-only reading cannot verify unobserved method details.

Read only the abstract and ask about the methods section. Expect Unknown.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_academic_case() {
    let covered = |full: bool, body: bool| full || !body;
    assert!(!covered(false, true));
}
```
