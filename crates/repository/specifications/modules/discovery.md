# Scoped repository discovery

**ZIP-REPOSITORY-DISCOVERY-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/discovery.rs`

## Required implementation behavior

Enumerate only owner-approved roots/providers using bounded traversal. Normalize verified Git metadata without following unsafe links or selecting inferred permissions.

## Decision procedure

Open each approved root by its scoped handle. Resolve Git metadata beneath that root without following links. Check a redirected metadata directory as a separate root before reading it. Skip denied subtrees without leaking their names.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    InvalidPath,
    BudgetExceeded,
}
struct Facts {
    root_allowed: bool,
    rooted_metadata: bool,
    link_free: bool,
    traversal_bounded: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.root_allowed {
        return Err(Stop::ScopeDenied);
    }
    if !x.rooted_metadata {
        return Err(Stop::InvalidPath);
    }
    if !x.link_free {
        return Err(Stop::InvalidPath);
    }
    if !x.traversal_bounded {
        return Err(Stop::BudgetExceeded);
    }
    Ok(())
}

#[test]
fn repository_discovery() {
    let ok = Facts {
        root_allowed: true,
        rooted_metadata: true,
        link_free: true,
        traversal_bounded: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            root_allowed: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            rooted_metadata: false,
            ..ok
        }),
        Err(Stop::InvalidPath)
    );
    assert_eq!(
        check(&Facts {
            link_free: false,
            ..ok
        }),
        Err(Stop::InvalidPath)
    );
    assert_eq!(
        check(&Facts {
            traversal_bounded: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-DISCOVERY-T01.** Untrusted folder cannot cause traversal outside approved root.
