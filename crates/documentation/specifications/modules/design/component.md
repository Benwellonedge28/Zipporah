# Identifiable file-level contract

**ZIP-DOCUMENTATION-DESIGN-COMPONENT-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/component.rs`

## Required implementation behavior

Pin intended source, types, ownership, effects, failure and fixture IDs. List unresolved interface decisions; maturity becomes D4 only when they are resolved.

## Decision contract

Resolve the intended source from inventory, then join its owner, API, error, effect and acceptance entries. Record implementation gaps separately from open interface decisions. Do not promote a component solely because every planned path has a document.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    path_pinned: bool,
    owner_present: bool,
    typed: bool,
    placeholders: u64,
    unresolved: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidSection,
    MissingSource,
}
#[derive(Debug, Eq, PartialEq)]
struct SubmitForReview;
fn decide(
    Observation {
        path_pinned,
        owner_present,
        typed,
        placeholders,
        unresolved,
    }: Observation,
) -> Result<SubmitForReview, DocumentationError> {
    if !path_pinned {
        return Err(DocumentationError::MissingSource);
    }
    if !owner_present || !typed || placeholders != 0 {
        return Err(DocumentationError::InvalidSection);
    }
    if unresolved != 0 {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(SubmitForReview)
}
#[test]
fn decisions() {
    let valid = Observation {
        path_pinned: true,
        owner_present: true,
        typed: true,
        placeholders: 0,
        unresolved: 0,
    };
    assert_eq!(decide(valid), Ok(SubmitForReview));
    assert_eq!(
        decide(Observation {
            path_pinned: false,
            ..valid
        }),
        Err(DocumentationError::MissingSource)
    );
    assert_eq!(
        decide(Observation {
            placeholders: 1,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            unresolved: 1,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-COMPONENT-T01.** A file with placeholders cannot qualify as implementation-ready.
