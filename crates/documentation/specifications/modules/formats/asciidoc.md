# Asciidoc safe adapter

**ZIP-DOCUMENTATION-FORMATS-ASCIIDOC-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/formats/asciidoc.rs`

## Required implementation behavior

Disable remote includes and executable substitutions by default; parse under bounded qualified adapter with explicit scope for local includes.

## Decision contract

Tokenize include and substitution directives without evaluating them. Resolve local targets only through the rooted pinned reader and reject cycles. Charge transitive bytes and depth before descent. A denied remote include yields an unavailable finding with zero fetches.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    remote: bool,
    executable: bool,
    includes_local: bool,
    include_authorized: bool,
    depth: u64,
    ceiling: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    BudgetExceeded,
    ScopeDenied,
}
#[derive(Debug, Eq, PartialEq)]
struct ParseLocal;
fn decide(
    Observation {
        remote,
        executable,
        includes_local,
        include_authorized,
        depth,
        ceiling,
    }: Observation,
) -> Result<ParseLocal, DocumentationError> {
    if remote || executable {
        return Err(DocumentationError::ScopeDenied);
    }
    if includes_local && !include_authorized {
        return Err(DocumentationError::ScopeDenied);
    }
    if depth > ceiling {
        return Err(DocumentationError::BudgetExceeded);
    }
    Ok(ParseLocal)
}
#[test]
fn decisions() {
    let valid = Observation {
        remote: false,
        executable: false,
        includes_local: true,
        include_authorized: true,
        depth: 2,
        ceiling: 2,
    };
    assert_eq!(decide(valid), Ok(ParseLocal));
    assert_eq!(
        decide(Observation {
            remote: true,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            include_authorized: false,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation { depth: 3, ..valid }),
        Err(DocumentationError::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-FORMATS-ASCIIDOC-T01.** A remote include triggers no network and is reported unavailable.
