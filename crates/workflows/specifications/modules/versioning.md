# Definition version compatibility

**ZIP-WORKFLOWS-VERSIONING-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/versioning.rs`

## Required implementation behavior

Pin declared schema, workflow revision and compile digest in stored plans; refuse implicit graph changes on resume.

## Decision contract

Compare stored origin and semantic seals before mapping any node checkpoint. Require capability revisions in the plan digest. A mismatched tuple leaves the old execution read-only and needs a separately reviewed plan.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    schema: u64,
    stored_rev: u64,
    requested_rev: u64,
    definition_matches: bool,
    plan_matches: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    StaleCheckpoint,
    UnsupportedVersion,
}
#[derive(Debug, Eq, PartialEq)]
struct ReuseCheckpoint;
fn decide(
    Observation {
        schema,
        stored_rev,
        requested_rev,
        definition_matches,
        plan_matches,
    }: Observation,
) -> Result<ReuseCheckpoint, WorkflowError> {
    if schema != 1 {
        return Err(WorkflowError::UnsupportedVersion);
    }
    if stored_rev != requested_rev || !definition_matches || !plan_matches {
        return Err(WorkflowError::StaleCheckpoint);
    }
    Ok(ReuseCheckpoint)
}
#[test]
fn decisions() {
    let valid = Observation {
        schema: 1,
        stored_rev: 7,
        requested_rev: 7,
        definition_matches: true,
        plan_matches: true,
    };
    assert_eq!(decide(valid), Ok(ReuseCheckpoint));
    assert_eq!(
        decide(Observation { schema: 2, ..valid }),
        Err(WorkflowError::UnsupportedVersion)
    );
    assert_eq!(
        decide(Observation {
            definition_matches: false,
            ..valid
        }),
        Err(WorkflowError::StaleCheckpoint)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-VERSIONING-T01.** Modified definition cannot reuse old checkpoints.
