# Document acceptance requirements

**ZIP-DOCUMENTATION-REQUIREMENTS-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/requirements.rs`

## Required implementation behavior

Pin target, required sections, claims and applicable repository conditions. Every required behavior gets accepting evidence or explicit blocked outcome.

## Decision contract

Freeze target, instructions and role before collecting requirements. Join every mandatory claim by stable ID to the pinned source and reviewed evidence. Count each matched ID once. A missing source blocks the claim even when every heading exists.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    target_matches: bool,
    required_sections: u64,
    present: u64,
    mandatory_claims: u64,
    sourced: u64,
    verified: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    EvidenceUnverified,
    InvalidSection,
    MissingSource,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct BindRequirements;
fn decide(
    Observation {
        target_matches,
        required_sections,
        present,
        mandatory_claims,
        sourced,
        verified,
    }: Observation,
) -> Result<BindRequirements, DocumentationError> {
    if !target_matches {
        return Err(DocumentationError::StaleCandidate);
    }
    if required_sections != present {
        return Err(DocumentationError::InvalidSection);
    }
    if mandatory_claims != sourced {
        return Err(DocumentationError::MissingSource);
    }
    if verified != sourced {
        return Err(DocumentationError::EvidenceUnverified);
    }
    Ok(BindRequirements)
}
#[test]
fn decisions() {
    let valid = Observation {
        target_matches: true,
        required_sections: 4,
        present: 4,
        mandatory_claims: 3,
        sourced: 3,
        verified: 3,
    };
    assert_eq!(decide(valid), Ok(BindRequirements));
    assert_eq!(
        decide(Observation {
            target_matches: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
    assert_eq!(
        decide(Observation {
            present: 3,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            sourced: 2,
            ..valid
        }),
        Err(DocumentationError::MissingSource)
    );
    assert_eq!(
        decide(Observation {
            verified: 2,
            ..valid
        }),
        Err(DocumentationError::EvidenceUnverified)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-REQUIREMENTS-T01.** Missing source for a mandatory claim blocks completion.
