# Ordered token/chunk delivery

**ZIP-INFERENCE-STREAMING-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/streaming.rs`

## Required implementation behavior

Assign monotonic sequence, enforce byte/token/account deadlines and backpressure, differentiate final completion from interrupted stream.

## Decision and ownership

Start at sequence one. Hold the same sequence while blocked and never extend the deadline. Charge tokens and bytes once at successful enqueue. End of stream without Finish is an interrupted response.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Emit,
    Expired,
    Gap,
    Budget,
    Backpressure,
    Finish,
    Overflow,
}
pub(crate) fn chunk(
    expected_seq: u64,
    received_seq: u64,
    budget_ok: bool,
    deadline_live: bool,
    queue_full: bool,
    terminal: bool,
) -> Decision {
    if !deadline_live {
        return Decision::Expired;
    }
    if expected_seq != received_seq {
        return Decision::Gap;
    }
    if !budget_ok {
        return Decision::Budget;
    }
    if queue_full {
        return Decision::Backpressure;
    }
    if terminal {
        return Decision::Finish;
    }
    if expected_seq == u64::MAX {
        return Decision::Overflow;
    }
    Decision::Emit
}
#[test]
fn check_chunk() {
    assert_eq!(chunk(1, 1, true, true, false, false), Decision::Emit);
    assert_eq!(chunk(1, 2, true, true, false, false), Decision::Gap);
    assert_eq!(chunk(1, 1, true, true, true, false), Decision::Backpressure);
    assert_eq!(chunk(2, 2, true, true, false, true), Decision::Finish);
}
```

## Acceptance

**ZIP-INFERENCE-STREAMING-T01.** Missing terminal marker prevents a completed response.
