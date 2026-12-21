# Bounded snapshot ancestry read

**ZIP-REPOSITORY-GIT-HISTORY-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/history.rs`

## Required implementation behavior

Walk immutable commit ancestry under cursor and revision algorithm. Mark truncation explicitly and normalize timestamps instead of treating them as topological order.

## Decision procedure

Walk the pinned parent graph with a visited set and deterministic object-ID tie breaks. Preserve unvisited parents in the continuation. A missing shallow parent leaves a gap. Normalize display times independently from graph ordering.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    VerificationMismatch,
}
struct Facts {
    expected_start_commit: [u8; 32],
    observed_start_commit: [u8; 32],
    expected_cursor_profile: [u8; 32],
    observed_cursor_profile: [u8; 32],
    parents_available: bool,
    frontier_empty: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_start_commit != x.observed_start_commit {
        return Err(Stop::StaleRevision);
    }
    if x.expected_cursor_profile != x.observed_cursor_profile {
        return Err(Stop::StaleRevision);
    }
    if !x.parents_available {
        return Err(Stop::VerificationMismatch);
    }
    if !x.frontier_empty {
        return Err(Stop::VerificationMismatch);
    }
    Ok(())
}

#[test]
fn repository_git_history() {
    let ok = Facts {
        expected_start_commit: [1; 32],
        observed_start_commit: [1; 32],
        expected_cursor_profile: [1; 32],
        observed_cursor_profile: [1; 32],
        parents_available: true,
        frontier_empty: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_start_commit: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            observed_cursor_profile: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            parents_available: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
    assert_eq!(
        check(&Facts {
            frontier_empty: false,
            ..ok
        }),
        Err(Stop::VerificationMismatch)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-HISTORY-T01.** Disconnected or shallow object graph never claims full history.
