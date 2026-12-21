# Versioned section templates

**ZIP-DOCUMENTATION-TEMPLATES-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/templates.rs`

## Required implementation behavior

Resolve template schema and role, retain immutable template ID and validate applicable sections. A template provides structure, never facts or authority.

## Decision contract

Load the exact template revision from the scoped registry. Intersect conditional sections with applicable requirements and retain required headings in declared order. Reject unresolved slots before staging. Require separate source evidence for all filled claims.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    schema: u64,
    role_matches: bool,
    sections_known: bool,
    digest_matches: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidPlan,
    InvalidSection,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct ApplyStructure;
fn decide(
    Observation {
        schema,
        role_matches,
        sections_known,
        digest_matches,
    }: Observation,
) -> Result<ApplyStructure, DocumentationError> {
    if schema != 1 || !role_matches {
        return Err(DocumentationError::InvalidPlan);
    }
    if !sections_known {
        return Err(DocumentationError::InvalidSection);
    }
    if !digest_matches {
        return Err(DocumentationError::StaleCandidate);
    }
    Ok(ApplyStructure)
}
#[test]
fn decisions() {
    let valid = Observation {
        schema: 1,
        role_matches: true,
        sections_known: true,
        digest_matches: true,
    };
    assert_eq!(decide(valid), Ok(ApplyStructure));
    assert_eq!(
        decide(Observation { schema: 2, ..valid }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            sections_known: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            digest_matches: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-TEMPLATES-T01.** Unsupported template version is rejected before authoring.
