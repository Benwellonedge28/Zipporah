# Resource- and scope-safe batching

**ZIP-INFERENCE-BATCHING-001 · v1.0 · Owner:** Inference maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/inference/src/batching.rs`

## Required implementation behavior

Group only compatible backend/model/workspace scope and authorized data class. Reserve summed capacity and keep per-request output boundaries.

## Decision and ownership

Use a separate batch per workspace, grant, disclosure class, backend revision, model and tokenizer. Reserve aggregate demand atomically before enqueue and route chunks by original request and sequence. A cancelled item never transfers its budget to a peer.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Append,
    Denied,
    Incompatible,
    ContextLimit,
}
pub(crate) fn append_item(
    same_scope: bool,
    same_shape: bool,
    used_tokens: u64,
    next_tokens: u64,
    cap_tokens: u64,
) -> Decision {
    if !same_scope {
        return Decision::Denied;
    }
    if !same_shape {
        return Decision::Incompatible;
    }
    if used_tokens
        .checked_add(next_tokens)
        .is_none_or(|x| x > cap_tokens)
    {
        return Decision::ContextLimit;
    }
    Decision::Append
}
#[test]
fn check_append_item() {
    assert_eq!(append_item(true, true, 4, 4, 8), Decision::Append);
    assert_eq!(append_item(false, true, 4, 4, 8), Decision::Denied);
    assert_eq!(append_item(true, true, 4, 5, 8), Decision::ContextLimit);
}
```

## Acceptance

**ZIP-INFERENCE-BATCHING-T01.** Two incompatible scopes cannot be combined even if shapes match.
