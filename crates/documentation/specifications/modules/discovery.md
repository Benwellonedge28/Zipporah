# Scoped document discovery

**ZIP-DOCUMENTATION-DISCOVERY-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/discovery.rs`

## Required implementation behavior

Read applicable repository instructions and pinned paths under cursor. Classify absent, unreadable, existent and unsupported separately.

## Decision contract

Freeze the tree and instruction chain at the cursor revision. Advance the cursor only after classifying each entry. Keep an unreadable or truncated range open for resumption. Report absence only after the entire authorized range is exhausted.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    scope_ok: bool,
    readable: bool,
    scan_complete: bool,
    supported: bool,
    found: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidSection,
    MissingSource,
    ScopeDenied,
    SourceUnavailable,
}
#[derive(Debug, Eq, PartialEq)]
struct ClassifyPresent;
fn decide(
    Observation {
        scope_ok,
        readable,
        scan_complete,
        supported,
        found,
    }: Observation,
) -> Result<ClassifyPresent, DocumentationError> {
    if !scope_ok {
        return Err(DocumentationError::ScopeDenied);
    }
    if !readable || !scan_complete {
        return Err(DocumentationError::SourceUnavailable);
    }
    if !supported {
        return Err(DocumentationError::InvalidSection);
    }
    if !found {
        return Err(DocumentationError::MissingSource);
    }
    Ok(ClassifyPresent)
}
#[test]
fn decisions() {
    let valid = Observation {
        scope_ok: true,
        readable: true,
        scan_complete: true,
        supported: true,
        found: true,
    };
    assert_eq!(decide(valid), Ok(ClassifyPresent));
    assert_eq!(
        decide(Observation {
            scope_ok: false,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            scan_complete: false,
            ..valid
        }),
        Err(DocumentationError::SourceUnavailable)
    );
    assert_eq!(
        decide(Observation {
            supported: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            found: false,
            ..valid
        }),
        Err(DocumentationError::MissingSource)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DISCOVERY-T01.** Truncated scan cannot yield definitive completeness.
