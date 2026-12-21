# Component integration contract

**ZIP-DOCUMENTATION-DESIGN-INTEGRATION-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/integration.rs`

## Required implementation behavior

Map both sides of the boundary, applicable version/feature, request authority, expected replies and fallback policy. Specify required fixture conditions.

## Decision contract

Match the caller request against the provider feature set and inclusive version range. Bind replies to operation identity, timeout and retry class. With no overlap, record unavailable capability and require a separately authorized fallback contract.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    request_version: u64,
    supported_min: u64,
    supported_max: u64,
    feature: bool,
    authority: bool,
    reply_bound: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    Conflict,
    InvalidSection,
    ScopeDenied,
}
#[derive(Debug, Eq, PartialEq)]
struct DocumentCompatiblePort;
fn decide(
    Observation {
        request_version,
        supported_min,
        supported_max,
        feature,
        authority,
        reply_bound,
    }: Observation,
) -> Result<DocumentCompatiblePort, DocumentationError> {
    if !authority {
        return Err(DocumentationError::ScopeDenied);
    }
    if !feature || request_version < supported_min || request_version > supported_max {
        return Err(DocumentationError::Conflict);
    }
    if !reply_bound {
        return Err(DocumentationError::InvalidSection);
    }
    Ok(DocumentCompatiblePort)
}
#[test]
fn decisions() {
    let valid = Observation {
        request_version: 2,
        supported_min: 1,
        supported_max: 2,
        feature: true,
        authority: true,
        reply_bound: true,
    };
    assert_eq!(decide(valid), Ok(DocumentCompatiblePort));
    assert_eq!(
        decide(Observation {
            authority: false,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            request_version: 3,
            ..valid
        }),
        Err(DocumentationError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            reply_bound: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-INTEGRATION-T01.** Unsupported version cannot be described as silently compatible.
