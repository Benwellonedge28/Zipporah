# Incremental bounded indexing

**ZIP-REPOSITORY-INDEXING-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/indexing.rs`

## Required implementation behavior

Read paths and Git blobs under snapshot, budget and access limits. Keep cursor and content IDs; skip unsupported/binary content explicitly with evidence.

## Decision procedure

Key index rows by repository, tree, blob and parser profile. Reuse unchanged objects only after validating access. Invalidate moved path projections, record skips explicitly and publish a new cursor only after the page is durable.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    StaleRevision,
    UnsupportedCapability,
    VerificationMismatch,
}
struct Facts {
    read_scope: bool,
    expected_snapshot: [u8; 32],
    observed_snapshot: [u8; 32],
    expected_cursor: [u8; 32],
    observed_cursor: [u8; 32],
    decoded_objects: bool,
    generation_complete: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.read_scope {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_snapshot != x.observed_snapshot {
        return Err(Stop::StaleRevision);
    }
    if x.expected_cursor != x.observed_cursor {
        return Err(Stop::StaleRevision);
    }
    if !x.decoded_objects {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.generation_complete {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_indexing() {
    let ok = Facts {
        read_scope: true,
        expected_snapshot: [1; 32],
        observed_snapshot: [1; 32],
        expected_cursor: [1; 32],
        observed_cursor: [1; 32],
        decoded_objects: true,
        generation_complete: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            read_scope: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_snapshot: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_cursor: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            decoded_objects: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            generation_complete: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-INDEXING-T01.** Changed file triggers only affected revisions; incomplete traversal does not masquerade as full index.
