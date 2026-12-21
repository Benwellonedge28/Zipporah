# Versioned memory record

**ZIP-MEMORY-RECORD-001 · v1.0 · Owner:** Memory maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/memory/src/record.rs`

## Required implementation behavior

Store typed scope/owner, kind, content digest, evidence refs, sensitivity, creation and retention policy. Treat payload as untrusted.

## Decision contract

Implement `fn validate(&mut self, record: &Record, payload: &[u8]) -> Result<(), Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Require known schema and classification, scope ownership, evidence, exact digest and strictly positive retention interval. Treat payload bytes as opaque data.

## Acceptance

**ZIP-MEMORY-RECORD-T01.** Unknown schema or classification prevents activation.

Use version 2 then an unknown sensitivity tag under version 1. Expect Invalid in both cases and no active record.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_validate() {
    let valid = |version, known: bool| version == 1 && known;
    assert!(!valid(2, true) && !valid(1, false));
}
```
