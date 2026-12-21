# Safe Markdown normalization

**ZIP-DOCUMENTATION-FORMATS-MARKDOWN-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/formats/markdown.rs`

## Required implementation behavior

Parse bounded input, retain headings and local refs, escape untrusted content for output; resolve repository links at pin without automatic external fetch.

## Decision contract

Resolve local links relative to the document directory at the pin. Decode once, reject traversal above root and symlink escape, then compare the exact heading slug under the chosen renderer. A planned forward link remains a pending obligation until verified in the final tree.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    same_tree: bool,
    escapes_root: bool,
    target_found: bool,
    anchor_matches: u64,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    BrokenLink,
    ScopeDenied,
    StaleCandidate,
}
#[derive(Debug, Eq, PartialEq)]
struct ResolveLocalLink;
fn decide(
    Observation {
        same_tree,
        escapes_root,
        target_found,
        anchor_matches,
    }: Observation,
) -> Result<ResolveLocalLink, DocumentationError> {
    if !same_tree {
        return Err(DocumentationError::StaleCandidate);
    }
    if escapes_root {
        return Err(DocumentationError::ScopeDenied);
    }
    if !target_found || anchor_matches != 1 {
        return Err(DocumentationError::BrokenLink);
    }
    Ok(ResolveLocalLink)
}
#[test]
fn decisions() {
    let valid = Observation {
        same_tree: true,
        escapes_root: false,
        target_found: true,
        anchor_matches: 1,
    };
    assert_eq!(decide(valid), Ok(ResolveLocalLink));
    assert_eq!(
        decide(Observation {
            same_tree: false,
            ..valid
        }),
        Err(DocumentationError::StaleCandidate)
    );
    assert_eq!(
        decide(Observation {
            escapes_root: true,
            ..valid
        }),
        Err(DocumentationError::ScopeDenied)
    );
    assert_eq!(
        decide(Observation {
            anchor_matches: 0,
            ..valid
        }),
        Err(DocumentationError::BrokenLink)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-FORMATS-MARKDOWN-T01.** Relative path escape or missing target yields typed finding.
