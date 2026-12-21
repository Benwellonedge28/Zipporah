# Workflow effect approval boundary

**ZIP-WORKFLOWS-APPROVAL-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/approval.rs`

## Required implementation behavior

Bind owner-approved effect digest, scope, step, exact plan and expiry. Present stale input as conflict; model output cannot approve.

## Decision contract

Governance authenticates the principal and scope. Bind the effect to ordered typed arguments and destination. Match all fields again at dispatch against the stored plan. A changed argument order needs a new approval even if its set of values is unchanged.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    owner_signed: bool,
    live_epoch: u64,
    grant_epoch: u64,
    now_ms: u64,
    expires_ms: u64,
    same_plan: bool,
    same_step: bool,
    same_effect: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Conflict,
    Denied,
}
#[derive(Debug, Eq, PartialEq)]
struct CheckDispatch;
fn decide(
    Observation {
        owner_signed,
        live_epoch,
        grant_epoch,
        now_ms,
        expires_ms,
        same_plan,
        same_step,
        same_effect,
    }: Observation,
) -> Result<CheckDispatch, WorkflowError> {
    if !owner_signed || live_epoch != grant_epoch || now_ms >= expires_ms {
        return Err(WorkflowError::Denied);
    }
    if !same_plan || !same_step || !same_effect {
        return Err(WorkflowError::Conflict);
    }
    Ok(CheckDispatch)
}
#[test]
fn decisions() {
    let valid = Observation {
        owner_signed: true,
        live_epoch: 3,
        grant_epoch: 3,
        now_ms: 89,
        expires_ms: 90,
        same_plan: true,
        same_step: true,
        same_effect: true,
    };
    assert_eq!(decide(valid), Ok(CheckDispatch));
    assert_eq!(
        decide(Observation {
            now_ms: 90,
            ..valid
        }),
        Err(WorkflowError::Denied)
    );
    assert_eq!(
        decide(Observation {
            same_effect: false,
            ..valid
        }),
        Err(WorkflowError::Conflict)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-APPROVAL-T01.** Reordered arguments or changed destination require renewed authority.
