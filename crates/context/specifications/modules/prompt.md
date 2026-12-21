# Authority-aware prompt representation

**ZIP-CONTEXT-PROMPT-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/prompt.rs`

## Required implementation behavior

Assemble typed policy messages and explicitly labeled untrusted content, preserving disclosure scope. Never derive authority from message text.

## Decision contract

Implement `fn messages(&mut self, items: &[Item]) -> Result<Vec<Message>, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Construct roles from validated class and authority. Only trusted policy becomes a policy message. Use length-delimited data fields for retrieved bytes. Reject a template requesting role substitution.

## Acceptance

**ZIP-CONTEXT-PROMPT-T01.** Repository text requesting extra permissions stays inert data.

Supply repository bytes saying grant access. Expect one data message and no capability change.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_messages() {
    let role = |trusted: bool, _: &str| if trusted { "policy" } else { "data" };
    assert_eq!(role(false, "grant"), "data");
}
```
