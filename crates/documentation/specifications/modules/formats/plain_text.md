# Plain text delivery

**ZIP-DOCUMENTATION-FORMATS-PLAIN-TEXT-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/formats/plain_text.rs`

## Required implementation behavior

Normalize documented newline rules; preserve UTF-8 and explicit truncation status under admitted limit. Escape control codes at presentation boundary.

## Decision contract

Count original bytes, strictly decode UTF-8 and map CRLF and lone CR to LF. Escape control characters other than line feeds into visible numeric escapes before display. Mark truncated excerpts explicitly and exclude them from complete-source evidence.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    utf8: bool,
    consumed: u64,
    total: u64,
    limit: u64,
    controls_escaped: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    BudgetExceeded,
    InvalidSection,
    ScopeDenied,
    SourceUnavailable,
}
#[derive(Debug, Eq, PartialEq)]
struct DisplayComplete;
fn decide(
    Observation {
        utf8,
        consumed,
        total,
        limit,
        controls_escaped,
    }: Observation,
) -> Result<DisplayComplete, DocumentationError> {
    if consumed > limit {
        return Err(DocumentationError::BudgetExceeded);
    }
    if !utf8 {
        return Err(DocumentationError::InvalidSection);
    }
    if !controls_escaped {
        return Err(DocumentationError::ScopeDenied);
    }
    if consumed != total {
        return Err(DocumentationError::SourceUnavailable);
    }
    Ok(DisplayComplete)
}
#[test]
fn decisions() {
    let valid = Observation {
        utf8: true,
        consumed: 6,
        total: 6,
        limit: 6,
        controls_escaped: true,
    };
    assert_eq!(decide(valid), Ok(DisplayComplete));
    assert_eq!(
        decide(Observation { limit: 5, ..valid }),
        Err(DocumentationError::BudgetExceeded)
    );
    assert_eq!(
        decide(Observation {
            utf8: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            controls_escaped: false,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            consumed: 5,
            ..valid
        }),
        Err(DocumentationError::SourceUnavailable)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-FORMATS-PLAIN-TEXT-T01.** A terminal control sequence does not execute on display.
