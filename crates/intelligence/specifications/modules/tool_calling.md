# Untrusted tool-call proposal

**ZIP-INTELLIGENCE-TOOL-CALLING-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/tool_calling.rs`

## Required implementation behavior

Parse proposed tool/version and arguments, validate schema and hand to authorized dispatcher. Provider response supplies no permission or invocation authority.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ToolCallingDecision { fn propose(&self, tool: Key, version: Key, arguments: Key, schema_ok: bool, current_grant: bool) -> core::result::Result<Key, Fault>; }`

Resolve the exact tool version and validate argument shape. A missing scoped grant blocks handoff. Return a reference to the validated argument proposal only. The dispatcher independently authorizes any effect.

## Acceptance

**ZIP-INTELLIGENCE-TOOL-CALLING-T01.** Generated text suggesting a write cannot execute without matching current grant.

A generated write with valid syntax and no grant yields ScopeDenied with zero tool calls.

Isolated predicate example for this fixture

```rust
#[test]
fn tool_calling_case() {
    let forward = |valid: bool, grant: bool| valid && grant;
    assert!(!forward(true, false));
}
```
