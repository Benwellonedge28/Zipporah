# Approved remote device placement

**ZIP-INFERENCE-HARDWARE-DISTRIBUTED-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/hardware/distributed.rs`

## Required implementation behavior

Pin authenticated worker, scope and epoch; negotiate capacity and authorize exact data transfer before requesting execution.

## Decision and ownership

Pin worker identity and capacity during negotiation. Bind the authorized input digest before sending any bytes. A late reply after lease replacement is reconciliation evidence only and cannot advance current work.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Accept,
    Denied,
    Stale,
    Mismatch,
}
pub(crate) fn worker_reply(
    authenticated: bool,
    transfer_approved: bool,
    issued_epoch: u64,
    live_epoch: u64,
    receipt_matches: bool,
) -> Decision {
    if !authenticated || !transfer_approved {
        return Decision::Denied;
    }
    if issued_epoch != live_epoch {
        return Decision::Stale;
    }
    if !receipt_matches {
        return Decision::Mismatch;
    }
    Decision::Accept
}
#[test]
fn check_worker_reply() {
    assert_eq!(worker_reply(true, true, 7, 7, true), Decision::Accept);
    assert_eq!(worker_reply(true, true, 7, 8, true), Decision::Stale);
}
```

## Acceptance

**ZIP-INFERENCE-HARDWARE-DISTRIBUTED-T01.** Stale remote worker cannot produce current verified result.
