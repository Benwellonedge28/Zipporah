# Bounded diagram specification

**ZIP-DOCUMENTATION-DIAGRAMS-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/diagrams.rs`

## Required implementation behavior

Validate supported syntax and scope before rendering; treat links/directives as inert data unless explicitly sanctioned. Persist source digest and renderer version.

## Decision contract

Inspect directives before resolving any paths. Deny external inputs. Run only a qualified local renderer with bounded output and no network. Bind artifact digest, renderer version and source digest before accepting the image.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    syntax_supported: bool,
    external_include: bool,
    renderer_approved: bool,
    source_pinned: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidSection,
    ScopeDenied,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct RenderIsolated;
fn decide(
    Observation {
        syntax_supported,
        external_include,
        renderer_approved,
        source_pinned,
    }: Observation,
) -> Result<RenderIsolated, DocumentationError> {
    if external_include || !renderer_approved {
        return Err(DocumentationError::ScopeDenied);
    }
    if !syntax_supported {
        return Err(DocumentationError::InvalidSection);
    }
    if !source_pinned {
        return Err(DocumentationError::StaleCandidate);
    }
    Ok(RenderIsolated)
}
#[test]
fn decisions() {
    let valid = Observation {
        syntax_supported: true,
        external_include: false,
        renderer_approved: true,
        source_pinned: true,
    };
    assert_eq!(decide(valid), Ok(RenderIsolated));
    assert_eq!(
        decide(Observation {
            external_include: true,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            syntax_supported: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation {
            source_pinned: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DIAGRAMS-T01.** External include and unqualified render command are denied.
