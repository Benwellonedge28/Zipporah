# Versioned request envelope

**ZIP-INTELLIGENCE-REQUEST-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/request.rs`

## Required implementation behavior

Bind model capabilities, authorized context, route scope, output shape, budgets and deadline. Validate compatibility and references before allocation.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait RequestDecision { fn validate(&self, context: Key, approved_context: Key, schema: Key, approved_schema: Key, tokens: u64, ceiling: u64) -> core::result::Result<Key, Fault>; }`

Require identical approved context and schema keys. Bind these to model capabilities and sensitivity in the immutable request. Enforce a positive token ceiling before allocation and return the context pin.

## Acceptance

**ZIP-INTELLIGENCE-REQUEST-T01.** Changed approved context or output schema requires current validation.

Change only schema S1 to S2 or context A to B. Either yields Stale and requires validation again.

Isolated predicate example for this fixture

```rust
#[test]
fn request_case() {
    let matches = |c: u8, s: u8| (c, s) == (1, 1);
    assert!(!matches(1, 2) && !matches(2, 1));
}
```
