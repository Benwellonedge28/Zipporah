# Embedded in-process provider

**ZIP-INTELLIGENCE-PROVIDERS-EMBEDDED-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/providers/embedded.rs`

## Required implementation behavior

Qualify compatible model/runtime and budget, use bounded output and cooperative cancellation. Provider does not bypass sandbox/policy admission.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersEmbeddedDecision { fn load(&self, runtime: Key, compatible: bool, needed_bytes: u64, available_bytes: u64) -> core::result::Result<Key, Fault>; }`

Check qualified runtime compatibility first. Refuse excess resident allocation before loading. Enforce the sandbox cancellation signal between bounded generation steps.

## Acceptance

**ZIP-INTELLIGENCE-PROVIDERS-EMBEDDED-T01.** Exhausted memory budget fails before model execution.

For 4097 required bytes and 4096 available expect BudgetExceeded and no model start.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_embedded_case() {
    assert_eq!(4096u64.checked_sub(4097), None);
}
```
