# Declarative workflow DTO

**ZIP-WORKFLOWS-DEFINITION-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/definition.rs`

## Required implementation behavior

Bind graph, inputs, typed capability names, policy references, budgets and explicit effect categories. Unknown mandatory fields fail strict decode.

## Decision contract

Index identifiers by exact normalized spelling before resolving typed references. Reject a duplicate even in a skipped branch. Require declared effect and resource ceilings on every leaf. Hand the immutable definition to compiler for dependency and expansion checks.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    known_fields: bool,
    unique_steps: bool,
    all_inputs_bound: bool,
    known_effects: bool,
    bounded: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    ExpansionLimit,
    InvalidDefinition,
    MissingInput,
    UnsupportedCapability,
}
#[derive(Debug, Eq, PartialEq)]
struct LowerDefinition;
fn decide(
    Observation {
        known_fields,
        unique_steps,
        all_inputs_bound,
        known_effects,
        bounded,
    }: Observation,
) -> Result<LowerDefinition, WorkflowError> {
    if !known_fields || !unique_steps {
        return Err(WorkflowError::InvalidDefinition);
    }
    if !all_inputs_bound {
        return Err(WorkflowError::MissingInput);
    }
    if !known_effects {
        return Err(WorkflowError::UnsupportedCapability);
    }
    if !bounded {
        return Err(WorkflowError::ExpansionLimit);
    }
    Ok(LowerDefinition)
}
#[test]
fn decisions() {
    let valid = Observation {
        known_fields: true,
        unique_steps: true,
        all_inputs_bound: true,
        known_effects: true,
        bounded: true,
    };
    assert_eq!(decide(valid), Ok(LowerDefinition));
    assert_eq!(
        decide(Observation {
            known_fields: false,
            ..valid
        }),
        Err(WorkflowError::InvalidDefinition)
    );
    assert_eq!(
        decide(Observation {
            all_inputs_bound: false,
            ..valid
        }),
        Err(WorkflowError::MissingInput)
    );
    assert_eq!(
        decide(Observation {
            known_effects: false,
            ..valid
        }),
        Err(WorkflowError::UnsupportedCapability)
    );
    assert_eq!(
        decide(Observation {
            bounded: false,
            ..valid
        }),
        Err(WorkflowError::ExpansionLimit)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-DEFINITION-T01.** Malformed descriptor cannot activate an operation.
