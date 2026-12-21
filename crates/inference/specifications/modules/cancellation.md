# Backend cancellation bridge

**ZIP-INFERENCE-CANCELLATION-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/cancellation.rs`

## Required implementation behavior

Stop new chunks, pass scoped signal, await confirmed session cleanup and preserve partial output or exact receipt. Keep leases while resource remains occupied.

## Decision and ownership

Fence output first and send one scoped signal. A zero grace interval triggers immediate supervision after signaling. Measure elapsed time from first cancellation and never reset on duplicate requests. Escalate at expiry while retaining pins until observed cleanup.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Release,
    SignalOnce,
    FenceAndRetain,
    AwaitCleanup,
}
pub(crate) fn drain(
    signal_sent: bool,
    confirmed: bool,
    elapsed_ms: u64,
    grace_ms: u64,
) -> Decision {
    if !signal_sent {
        return Decision::SignalOnce;
    }
    if !confirmed && elapsed_ms >= grace_ms {
        return Decision::FenceAndRetain;
    }
    if !confirmed {
        return Decision::AwaitCleanup;
    }
    Decision::Release
}
#[test]
fn check_drain() {
    assert_eq!(drain(true, true, 10, 10), Decision::Release);
    assert_eq!(drain(true, false, 10, 10), Decision::FenceAndRetain);
    assert_eq!(drain(true, false, 9, 10), Decision::AwaitCleanup);
    assert_eq!(drain(false, false, 0, 10), Decision::SignalOnce);
}
```

## Acceptance

**ZIP-INFERENCE-CANCELLATION-T01.** Cancelled handle does not imply device memory released.
