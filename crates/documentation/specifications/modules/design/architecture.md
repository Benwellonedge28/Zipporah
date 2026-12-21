# Architecture design contract

**ZIP-DOCUMENTATION-DESIGN-ARCHITECTURE-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/architecture.rs`

## Required implementation behavior

Document tiers, trust boundaries, dependency direction and operational constraints with exact component references. Distinguish approved facts and proposed architecture.

## Decision contract

Compare actual directed edges against the pinned allowlist by exact source and destination, then detect cycles with a bounded topological traversal. Count forbidden edges separately so an omitted allowed edge cannot mask an unauthorized dependency. Mark future tiers as proposals.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    known_nodes: bool,
    declared_edges: u64,
    observed_allowed: u64,
    forbidden: u64,
    cycle: bool,
    classified: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidPlan,
    UnsupportedClaim,
}
#[derive(Debug, Eq, PartialEq)]
struct AcceptGraph;
fn decide(
    Observation {
        known_nodes,
        declared_edges,
        observed_allowed,
        forbidden,
        cycle,
        classified,
    }: Observation,
) -> Result<AcceptGraph, DocumentationError> {
    if !known_nodes || cycle || forbidden != 0 || observed_allowed > declared_edges {
        return Err(DocumentationError::InvalidPlan);
    }
    if !classified {
        return Err(DocumentationError::UnsupportedClaim);
    }
    Ok(AcceptGraph)
}
#[test]
fn decisions() {
    let valid = Observation {
        known_nodes: true,
        declared_edges: 4,
        observed_allowed: 4,
        forbidden: 0,
        cycle: false,
        classified: true,
    };
    assert_eq!(decide(valid), Ok(AcceptGraph));
    assert_eq!(
        decide(Observation {
            forbidden: 1,
            ..valid
        }),
        Err(DocumentationError::InvalidPlan)
    );
    assert_eq!(
        decide(Observation {
            classified: false,
            ..valid
        }),
        Err(DocumentationError::UnsupportedClaim)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-ARCHITECTURE-T01.** Undeclared cross-layer dependency is rejected by graph evidence.
