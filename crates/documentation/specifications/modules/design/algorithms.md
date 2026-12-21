# Implementation algorithm description

**ZIP-DOCUMENTATION-DESIGN-ALGORITHMS-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/algorithms.rs`

## Required implementation behavior

State ordered inputs, steps, failure precedence, complexity/resource bounds and cancellation points. Binding external effects require a reconciliation path.

## Decision contract

Walk numbered branches in input order. Require an error precedence and resource charge for every branch. At each external submission identify its durable operation key, last safe cancellation point and reconciliation read. Block a blind retry edge.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    ordered: bool,
    cost_bounded: bool,
    cancel_point: bool,
    external: bool,
    reconcile: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidSection,
}
#[derive(Debug, Eq, PartialEq)]
struct AcceptProcedure;
fn decide(
    Observation {
        ordered,
        cost_bounded,
        cancel_point,
        external,
        reconcile,
    }: Observation,
) -> Result<AcceptProcedure, DocumentationError> {
    if !ordered || !cost_bounded || !cancel_point {
        return Err(DocumentationError::InvalidSection);
    }
    if external && !reconcile {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(AcceptProcedure)
}
#[test]
fn decisions() {
    let valid = Observation {
        ordered: true,
        cost_bounded: true,
        cancel_point: true,
        external: true,
        reconcile: true,
    };
    assert_eq!(decide(valid), Ok(AcceptProcedure));
    assert_eq!(
        decide(Observation {
            cost_bounded: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            reconcile: false,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-ALGORITHMS-T01.** An algorithm lacking unknown-outcome handling fails effect gate.
