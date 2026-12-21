# Workflow service boundary

**ZIP-WORKFLOWS-LIB-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/lib.rs`

## Required implementation behavior

Export definition, validation, compiler and execution ports; capability actions go through typed services. No effects on import.

## Decision contract

Pass parser and compiler by shared reference. In validation mode return the plan diagnostics without creating scheduler jobs. In execution mode require a compatible injected adapter and run live admission separately.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    schema: u64,
    validation_only: bool,
    adapter_enabled: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    Unavailable,
    UnsupportedVersion,
}
#[derive(Debug, Eq, PartialEq)]
struct ComposeService;
fn decide(
    Observation {
        schema,
        validation_only,
        adapter_enabled,
    }: Observation,
) -> Result<ComposeService, WorkflowError> {
    if schema != 1 {
        return Err(WorkflowError::UnsupportedVersion);
    }
    if !validation_only && !adapter_enabled {
        return Err(WorkflowError::Unavailable);
    }
    Ok(ComposeService)
}
#[test]
fn decisions() {
    let valid = Observation {
        schema: 1,
        validation_only: true,
        adapter_enabled: false,
    };
    assert_eq!(decide(valid), Ok(ComposeService));
    assert_eq!(
        decide(Observation { schema: 2, ..valid }),
        Err(WorkflowError::UnsupportedVersion)
    );
    assert_eq!(
        decide(Observation {
            validation_only: false,
            ..valid
        }),
        Err(WorkflowError::Unavailable)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-LIB-T01.** Parsing and validating workflow works with all effect adapters disabled.
