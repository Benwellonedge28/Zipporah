# Context failure vocabulary

**ZIP-CONTEXT-ERROR-001 · v1.0 · Owner:** Context maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/context/src/error.rs`

## Required implementation behavior

Distinguish out-of-scope, required context overflow, tokenizer unavailable, stale pin and capacity exhausted. Omit rejected data in errors.

## Decision contract

Implement `fn diagnostic(&mut self, failure: Fault) -> Result<Code, Fault>;` on this module's Decision trait. Import the [shared types and lifecycle](../../DESIGN.md) from `crate::decision`. The shared admission, failure order, ownership and recovery rules apply.

Translate only the public failure class. Suppress identifiers, sensitive paths and provider details even for a nested cause. Treat missing permission before size diagnostics.

## Acceptance

**ZIP-CONTEXT-ERROR-T01.** Sensitive path content cannot appear in rejection output.

Deny a source named PRIVATE with invalid range. Require only Denied on both trace and client channels.

This isolated example checks one local rule. Run the complete case above against the integrated adapter before claiming acceptance.

```rust
#[test]
fn check_diagnostic() {
    let public = |_: &str| "Denied";
    assert_eq!(public("PRIVATE"), "Denied");
}
```
