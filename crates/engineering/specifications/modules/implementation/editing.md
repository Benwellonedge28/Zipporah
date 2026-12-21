# Conditional edits

**ZIP-ENGINEERING-IMPLEMENTATION-EDITING-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/editing.rs`

## Required implementation behavior

Resolve exact base and file identity, normalize scoped ranges and expected blob. Preserve unrelated work and refuse stale changes.

## Decision procedure

Resolve the path against the leased base, compare the exact preimage and sort half-open byte ranges by start. Reject overlapping replacements and duplicate insertion points. Apply right to left in scratch and compare untouched spans before staging.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    PatchConflict,
    Invalid,
}
struct Facts {
    allowed_path: bool,
    expected_blob: [u8; 32],
    observed_blob: [u8; 32],
    ranges_valid: bool,
    disjoint: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.allowed_path {
        return Err(Stop::Denied);
    }
    if x.expected_blob != x.observed_blob {
        return Err(Stop::PatchConflict);
    }
    if !x.ranges_valid {
        return Err(Stop::Invalid);
    }
    if !x.disjoint {
        return Err(Stop::PatchConflict);
    }
    Ok(())
}

#[test]
fn engineering_implementation_editing() {
    let ok = Facts {
        allowed_path: true,
        expected_blob: [1; 32],
        observed_blob: [1; 32],
        ranges_valid: true,
        disjoint: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            allowed_path: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_blob: [2; 32],
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
    assert_eq!(
        check(&Facts {
            ranges_valid: false,
            ..ok
        }),
        Err(Stop::Invalid)
    );
    assert_eq!(
        check(&Facts {
            disjoint: false,
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-EDITING-T01.** Concurrent edit cannot be overwritten by stale exact blob.
