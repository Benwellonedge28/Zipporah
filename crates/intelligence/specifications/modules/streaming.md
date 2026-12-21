# Bounded ordered response stream

**ZIP-INTELLIGENCE-STREAMING-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/streaming.rs`

## Required implementation behavior

Require monotonic chunks and terminal marker, enforce cancellation, deadline and backpressure, preserve received prefix as incomplete on error.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait StreamingDecision { fn advance(&self, expected: u64, actual: u64, bytes: u64, terminal: bool, connected: bool, writable: bool) -> core::result::Result<Progress, Fault>; }`

Start at sequence 0. Reject duplicate or skipped chunks as InvalidOutput. Charge cumulative bytes before publication. A disconnect without terminal is Partial. Under backpressure return Wait without consuming. A terminal chunk returns Done, otherwise return checked Next(expected + 1).

## Acceptance

**ZIP-INTELLIGENCE-STREAMING-T01.** Missing final marker never yields successful complete response.

Consume 0 then 1. Chunk 3 is InvalidOutput. Disconnect before terminal at sequence 2 gives Partial. Wait at 2 leaves 2 expected.

Isolated predicate example for this fixture

```rust
#[test]
fn streaming_case() {
    let next = |expected: u64, seq: u64| {
        if seq == expected {
            expected.checked_add(1)
        } else {
            None
        }
    };
    assert_eq!(next(2, 3), None);
    assert_eq!(next(0, 0), Some(1));
}
```
