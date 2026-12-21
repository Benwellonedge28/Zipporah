# HTML output adapter

**ZIP-DOCUMENTATION-FORMATS-HTML-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/formats/html.rs`

## Required implementation behavior

Serialize sanitized content under safe allowed elements; never execute embedded scripts in source or generated preview. Do not read subresources by default.

## Decision contract

Build an inert bounded tree. Drop script nodes and their contents, remove event attributes and disallowed URL schemes and serialize text with escaping. Check the resulting tree again before display. Never let a preview retrieve subresources.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    parsed: bool,
    active_elements_remaining: u64,
    event_attributes: u64,
    automatic_fetches: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidSection,
    ScopeDenied,
}
#[derive(Debug, Eq, PartialEq)]
struct EmitSanitizedTree;
fn decide(
    Observation {
        parsed,
        active_elements_remaining,
        event_attributes,
        automatic_fetches,
    }: Observation,
) -> Result<EmitSanitizedTree, DocumentationError> {
    if !parsed {
        return Err(DocumentationError::InvalidSection);
    }
    if active_elements_remaining != 0 || event_attributes != 0 || automatic_fetches != 0 {
        return Err(DocumentationError::ScopeDenied);
    }
    Ok(EmitSanitizedTree)
}
#[test]
fn decisions() {
    let valid = Observation {
        parsed: true,
        active_elements_remaining: 0,
        event_attributes: 0,
        automatic_fetches: 0,
    };
    assert_eq!(decide(valid), Ok(EmitSanitizedTree));
    assert_eq!(
        decide(Observation {
            parsed: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            active_elements_remaining: 1,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-FORMATS-HTML-T01.** An embedded script is removed or escaped consistently by policy.
