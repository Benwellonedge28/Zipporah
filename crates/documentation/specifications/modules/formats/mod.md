# Document format adapters

**ZIP-DOCUMENTATION-FORMATS-MOD-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/formats/mod.rs`

## Required implementation behavior

Resolve qualified format adapter and version for scoped source and output. Format parsing cannot perform network, shell or publication.

## Decision contract

Look up the exact format and compatible adapter version in the approved registry. Unsupported formats have no raw fallback. Inject a bounded reader without network, command execution or publication ports.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    qualified: bool,
    requested_version: u64,
    adapter_version: u64,
    format_allowed: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    ScopeDenied,
    SourceUnavailable,
}
#[derive(Debug, Eq, PartialEq)]
struct SelectReader;
fn decide(
    Observation {
        qualified,
        requested_version,
        adapter_version,
        format_allowed,
    }: Observation,
) -> Result<SelectReader, DocumentationError> {
    if !format_allowed {
        return Err(DocumentationError::ScopeDenied);
    }
    if !qualified || requested_version != adapter_version {
        return Err(DocumentationError::SourceUnavailable);
    }
    Ok(SelectReader)
}
#[test]
fn decisions() {
    let valid = Observation {
        qualified: true,
        requested_version: 1,
        adapter_version: 1,
        format_allowed: true,
    };
    assert_eq!(decide(valid), Ok(SelectReader));
    assert_eq!(
        decide(Observation {
            format_allowed: false,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            adapter_version: 2,
            ..valid
        }),
        Err(DocumentationError::SourceUnavailable)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-FORMATS-MOD-T01.** Unqualified adapter returns unsupported rather than passing raw data through.
