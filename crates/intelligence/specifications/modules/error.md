# Inference decision errors

**ZIP-INTELLIGENCE-ERROR-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/error.rs`

## Required implementation behavior

Distinguish no route, incompatible capability, denied disclosure, quota, invalid structured output, cancellation, partial stream and provider failure.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ErrorDecision { fn interrupt(&self, received: u64, cancelled: bool, disconnected: bool) -> core::result::Result<Option<Fault>, Fault>; }`

A nonempty interrupted prefix yields Partial ahead of cancellation or transport errors. Otherwise report cancellation before connection loss. Return None on an uninterrupted observation.

## Acceptance

**ZIP-INTELLIGENCE-ERROR-T01.** Partial stream is never emitted as a complete response.

Disconnect after one chunk even when JSON looks complete. Expect Some(Partial).

Isolated predicate example for this fixture

```rust
#[test]
fn error_case() {
    let partial = |n: u64, lost: bool| n > 0 && lost;
    assert!(partial(1, true));
}
```
