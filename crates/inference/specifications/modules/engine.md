# Admitted inference engine

**ZIP-INFERENCE-ENGINE-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/engine.rs`

## Required implementation behavior

Validate model/tokenizer identity, effective context and output limits, device capability and live lease. Dispatch bounded session; preserve cleanup obligation.

## Decision and ownership

Compare the verified tokenizer digest to the manifest binding before counting tokens. Include reserved output in the window. Acquire a generation slot and memory lease together before allocation. Publish the handle only after a successful backend load.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Mismatch,
    UnsupportedDevice,
    Denied,
    ContextLimit,
}
pub(crate) fn preflight(
    pair_matches: bool,
    device_ok: bool,
    lease_live: bool,
    input_tokens: u64,
    output_tokens: u64,
    context_tokens: u64,
    output_cap_tokens: u64,
) -> Decision {
    if !pair_matches {
        return Decision::Mismatch;
    }
    if !device_ok {
        return Decision::UnsupportedDevice;
    }
    if !lease_live {
        return Decision::Denied;
    }
    if output_tokens == 0
        || output_tokens > output_cap_tokens
        || input_tokens
            .checked_add(output_tokens)
            .is_none_or(|x| x > context_tokens)
    {
        return Decision::ContextLimit;
    }
    Decision::Prepare
}
#[test]
fn check_preflight() {
    assert_eq!(preflight(true, true, true, 6, 2, 8, 2), Decision::Prepare);
    assert_eq!(preflight(false, true, true, 6, 2, 8, 2), Decision::Mismatch);
    assert_eq!(
        preflight(true, true, true, 7, 2, 8, 2),
        Decision::ContextLimit
    );
}
```

## Acceptance

**ZIP-INFERENCE-ENGINE-T01.** Oversize request is denied before backend allocation.
