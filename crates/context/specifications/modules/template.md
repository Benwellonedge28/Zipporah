# Qualified prompt template adapter

**ZIP-CONTEXT-TEMPLATE-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/template.rs`

## Required implementation behavior

Pin template identity and tokenizer, validate inputs and escape embedded data. Render bounded bytes without arbitrary executable evaluation.

## Decision contract

Implement `fn render(&mut self, binding: &Binding, fields: &[Message], max_bytes: u64) -> Result<Vec<u8>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Validate pinned template and tokenizer. Expand approved slots once, encoding each data field with its byte length. Never evaluate inserted syntax. Measure final bytes before release.

## Acceptance

**ZIP-CONTEXT-TEMPLATE-T01.** Untrusted interpolation cannot create a trusted-role message.

Insert a literal role placeholder inside a data slot. Expect exactly one data field. Repeat one byte below rendered size and expect Capacity.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_render() {
    let render = |s: &str| format!("{}:{}", s.len(), s);
    assert_eq!(render("{role}"), "6:{role}");
}
```
