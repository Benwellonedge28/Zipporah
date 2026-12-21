# Versioned workflow registry

**ZIP-WORKFLOWS-REGISTRY-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/registry.rs`

## Required implementation behavior

Index qualified workflow identity and immutable revisions. Activation changes pointer with compare-and-swap and durable evidence.

## Decision contract

Index exact identity and revision separately from aliases. Lock the alias and revision in canonical key order and recheck the current pointer. Atomically write the incremented pointer and evidence through the injected journal. Reconcile ambiguous writes by original request.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    qualified: bool,
    alias_collision: bool,
    expected: u64,
    current: u64,
    evidence_bound: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Conflict,
    InvalidArtifact,
    Overflow,
    UnsupportedCapability,
}
#[derive(Debug, Eq, PartialEq)]
struct CompareAndActivate;
fn decide(
    Observation {
        qualified,
        alias_collision,
        expected,
        current,
        evidence_bound,
    }: Observation,
) -> Result<CompareAndActivate, WorkflowError> {
    if !qualified {
        return Err(WorkflowError::UnsupportedCapability);
    }
    if alias_collision || current != expected {
        return Err(WorkflowError::Conflict);
    }
    if !evidence_bound {
        return Err(WorkflowError::InvalidArtifact);
    }
    if current == u64::MAX {
        return Err(WorkflowError::Overflow);
    }
    Ok(CompareAndActivate)
}
#[test]
fn decisions() {
    let valid = Observation {
        qualified: true,
        alias_collision: false,
        expected: 8,
        current: 8,
        evidence_bound: true,
    };
    assert_eq!(decide(valid), Ok(CompareAndActivate));
    assert_eq!(
        decide(Observation {
            qualified: false,
            ..valid
        }),
        Err(WorkflowError::UnsupportedCapability)
    );
    assert_eq!(
        decide(Observation {
            alias_collision: true,
            ..valid
        }),
        Err(WorkflowError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            evidence_bound: false,
            ..valid
        }),
        Err(WorkflowError::InvalidArtifact)
    );
    assert_eq!(
        decide(Observation {
            current: u64::MAX,
            expected: u64::MAX,
            ..valid
        }),
        Err(WorkflowError::Overflow)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-REGISTRY-T01.** Identical aliases cannot shadow approved exact version.
