# Typed completion and evidence

**ZIP-INTELLIGENCE-RESPONSE-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/response.rs`

## Required implementation behavior

Represent complete, incomplete, rejected and cancelled results with usage and provider/adapter provenance. Structured fields validate before acceptance.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ResponseDecision { fn finish(&self, provider: Key, terminal: bool, valid: bool, cancelled: bool, received: u64) -> core::result::Result<Completion, Fault>; }`

Keep the provider and usage record even after interruption. A cancelled nonempty prefix stays Incomplete. Cancellation with no bytes is Cancelled. Without a terminal marker return Incomplete. Otherwise invalid output is Rejected and valid output Complete.

## Acceptance

**ZIP-INTELLIGENCE-RESPONSE-T01.** Interrupted output is marked incomplete even if syntactically valid.

Send a complete-looking object without the terminal marker. Expect Incomplete and no structured proposal.

Isolated predicate example for this fixture

```rust
#[test]
fn response_case() {
    let complete = |terminal: bool, valid: bool| terminal && valid;
    assert!(!complete(false, true));
}
```
