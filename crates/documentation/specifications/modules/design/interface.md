# Typed interface specification

**ZIP-DOCUMENTATION-DESIGN-INTERFACE-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/interface.rs`

## Required implementation behavior

Record Rust signatures, lifetimes, units, semantics, compatibility and error behavior. Actual qualification fixture must match authoritative declarations.

## Decision contract

Compare parameters in declaration order, including receiver mutability, generics, borrowed lifetimes, result and typed errors. Compare effect version separately even for binary-compatible signatures. Bind the downstream compilation result to the reviewed declaration digest.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    same_parameter_types: bool,
    same_lifetimes: bool,
    same_units: bool,
    same_effects: bool,
    fixture_current: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    Conflict,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct AttachInterfaceProof;
fn decide(
    Observation {
        same_parameter_types,
        same_lifetimes,
        same_units,
        same_effects,
        fixture_current,
    }: Observation,
) -> Result<AttachInterfaceProof, DocumentationError> {
    if !same_parameter_types || !same_lifetimes || !same_units || !same_effects {
        return Err(DocumentationError::Conflict);
    }
    if !fixture_current {
        return Err(DocumentationError::StaleCandidate);
    }
    Ok(AttachInterfaceProof)
}
#[test]
fn decisions() {
    let valid = Observation {
        same_parameter_types: true,
        same_lifetimes: true,
        same_units: true,
        same_effects: true,
        fixture_current: true,
    };
    assert_eq!(decide(valid), Ok(AttachInterfaceProof));
    assert_eq!(
        decide(Observation {
            same_parameter_types: false,
            ..valid
        }),
        Err(DocumentationError::Conflict)
    );
    assert_eq!(
        decide(Observation {
            fixture_current: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-INTERFACE-T01.** Mismatched typed parameter or state-changing effect version blocks review.
