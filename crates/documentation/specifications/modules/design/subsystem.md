# Subsystem contract

**ZIP-DOCUMENTATION-DESIGN-SUBSYSTEM-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/subsystem.rs`

## Required implementation behavior

Specify responsibilities, actors, state, dependencies, policy and independent acceptance for the subsystem. Trace its contract to explicit component files.

## Decision contract

Walk the component inventory and enumerate producer and consumer pairs. Require policy owner, transition guards and response handling for each distinct crossing. Match each pair to one versioned protocol and a separate acceptance scenario.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    actors_bound: bool,
    components: u64,
    resolved: u64,
    boundaries: u64,
    protocols: u64,
    independent_case: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidPlan,
    InvalidSection,
}
#[derive(Debug, Eq, PartialEq)]
struct AcceptSubsystemMap;
fn decide(
    Observation {
        actors_bound,
        components,
        resolved,
        boundaries,
        protocols,
        independent_case,
    }: Observation,
) -> Result<AcceptSubsystemMap, DocumentationError> {
    if !actors_bound || components != resolved {
        return Err(DocumentationError::InvalidPlan);
    }
    if boundaries != protocols {
        return Err(DocumentationError::InvalidSection);
    }
    if !independent_case {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(AcceptSubsystemMap)
}
#[test]
fn decisions() {
    let valid = Observation {
        actors_bound: true,
        components: 3,
        resolved: 3,
        boundaries: 2,
        protocols: 2,
        independent_case: true,
    };
    assert_eq!(decide(valid), Ok(AcceptSubsystemMap));
    assert_eq!(
        decide(Observation {
            resolved: 2,
            ..valid
        }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            protocols: 1,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            independent_case: false,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-SUBSYSTEM-T01.** Missing inter-component protocol remains design blocker.
