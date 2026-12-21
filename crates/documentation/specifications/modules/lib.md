# Documentation service facade

**ZIP-DOCUMENTATION-LIB-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/lib.rs`

## Required implementation behavior

Expose bounded read, plan, author, validate and seal contracts. Publication uses an independently authorized repository port.

## Decision contract

Construct a read-only parser from an admitted immutable source. Keep authoring and sealing on separate ports. Only the publication caller may inject a repository writer after verification and a new authorization check.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    pinned: bool,
    admitted: bool,
    publication_attached: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    BudgetExceeded,
    MissingSource,
    ScopeDenied,
}
#[derive(Debug, Eq, PartialEq)]
struct ConstructReader;
fn decide(
    Observation {
        pinned,
        admitted,
        publication_attached,
    }: Observation,
) -> Result<ConstructReader, DocumentationError> {
    if publication_attached {
        return Err(DocumentationError::ScopeDenied);
    }
    if !pinned {
        return Err(DocumentationError::MissingSource);
    }
    if !admitted {
        return Err(DocumentationError::BudgetExceeded);
    }
    Ok(ConstructReader)
}
#[test]
fn decisions() {
    let valid = Observation {
        pinned: true,
        admitted: true,
        publication_attached: false,
    };
    assert_eq!(decide(valid), Ok(ConstructReader));
    assert_eq!(
        decide(Observation {
            publication_attached: true,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            pinned: false,
            ..valid
        }),
        Err(DocumentationError::MissingSource)
    );
    assert_eq!(
        decide(Observation {
            admitted: false,
            ..valid
        }),
        Err(DocumentationError::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-LIB-T01.** Constructing parser cannot trigger Git publication.
