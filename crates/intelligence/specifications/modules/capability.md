# Provider capability negotiation

**ZIP-INTELLIGENCE-CAPABILITY-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/capability.rs`

## Required implementation behavior

Compare required version, modality, context, tools/structured response and deployment locality; reject incompatible or unknown claims.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait CapabilityDecision { fn matches(&self, required: u64, offered: u64, compatible: bool, context_tokens: u64, window_tokens: u64) -> core::result::Result<bool, Fault>; }`

Use the negotiated capability bitmap for modalities, tools and schema support. Require known version and locality compatibility, all required bits and sufficient window size. Reject unknown bits during negotiation.

## Acceptance

**ZIP-INTELLIGENCE-CAPABILITY-T01.** A text-only adapter cannot satisfy an image request.

With text bit 1 and image bit 2, required 2 and offered 1 give false even with free context.

Isolated predicate example for this fixture

```rust
#[test]
fn capability_case() {
    let fits = |need: u64, have: u64| need & have == need;
    assert!(!fits(2, 1));
}
```
