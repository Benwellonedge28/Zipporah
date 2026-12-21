# Design authoring role boundaries

**ZIP-DOCUMENTATION-DESIGN-MOD-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/mod.rs`

## Required implementation behavior

Route architecture, subsystem and component drafts to their declared contract roles; link shared definitions and preserve owner metadata.

## Decision contract

Dispatch tag 1 to architecture, 2 to subsystem and 3 to component. These are local discriminants only. Preserve the declared owner, schema and shared definition references. Run the role-specific validators before issuing a finding.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    role: u64,
    schema: u64,
    owner_bound: bool,
    links_resolved: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    BrokenLink,
    InvalidPlan,
    InvalidSection,
}
#[derive(Debug, Eq, PartialEq)]
struct DispatchRole;
fn decide(
    Observation {
        role,
        schema,
        owner_bound,
        links_resolved,
    }: Observation,
) -> Result<DispatchRole, DocumentationError> {
    if !matches!(role, 1..=3) || schema != 1 {
        return Err(DocumentationError::InvalidPlan);
    }
    if !owner_bound {
        return Err(DocumentationError::InvalidSection);
    }
    if !links_resolved {
        return Err(DocumentationError::BrokenLink);
    }
    Ok(DispatchRole)
}
#[test]
fn decisions() {
    let valid = Observation {
        role: 2,
        schema: 1,
        owner_bound: true,
        links_resolved: true,
    };
    assert_eq!(decide(valid), Ok(DispatchRole));
    assert_eq!(
        decide(Observation { role: 0, ..valid }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            owner_bound: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            links_resolved: false,
            ..valid
        }),
        Err(DocumentationError::BrokenLink)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-MOD-T01.** Unsupported document role cannot silently select generic complete status.
