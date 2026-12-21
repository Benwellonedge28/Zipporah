# Typed scoped workflow values

**ZIP-WORKFLOWS-VARIABLES-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/variables.rs`

## Required implementation behavior

Resolve immutable inputs, typed outputs and default values without widening scope. Redact secret references and reject unsafe reference expansion.

## Decision contract

Resolve only declared inputs and upstream output handles. Explicit absence may select a typed default. Reject a supplied value of the wrong type even if a default exists. Preserve secrets as scoped handles through all substitutions and redact their presentation.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    authorized: bool,
    secret_ref: bool,
    raw_export: bool,
    supplied: bool,
    default_present: bool,
    type_matches: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Denied,
    InvalidDefinition,
    MissingInput,
}
#[derive(Debug, Eq, PartialEq)]
struct BindTypedReference;
fn decide(
    Observation {
        authorized,
        secret_ref,
        raw_export,
        supplied,
        default_present,
        type_matches,
    }: Observation,
) -> Result<BindTypedReference, WorkflowError> {
    if !authorized || (secret_ref && raw_export) {
        return Err(WorkflowError::Denied);
    }
    if !supplied && !default_present {
        return Err(WorkflowError::MissingInput);
    }
    if !type_matches {
        return Err(WorkflowError::InvalidDefinition);
    }
    Ok(BindTypedReference)
}
#[test]
fn decisions() {
    let valid = Observation {
        authorized: true,
        secret_ref: true,
        raw_export: false,
        supplied: false,
        default_present: true,
        type_matches: true,
    };
    assert_eq!(decide(valid), Ok(BindTypedReference));
    assert_eq!(
        decide(Observation {
            raw_export: true,
            ..valid
        }),
        Err(WorkflowError::Denied)
    );
    assert_eq!(
        decide(Observation {
            default_present: false,
            ..valid
        }),
        Err(WorkflowError::MissingInput)
    );
    assert_eq!(
        decide(Observation {
            type_matches: false,
            ..valid
        }),
        Err(WorkflowError::InvalidDefinition)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-VARIABLES-T01.** A secret reference cannot become serialized raw string.
