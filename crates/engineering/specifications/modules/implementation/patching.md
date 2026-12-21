# Validated patch application

**ZIP-ENGINEERING-IMPLEMENTATION-PATCHING-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/patching.rs`

## Required implementation behavior

Parse bounded typed patch, validate old/new paths, modes and provenance, stage isolated diff and reject partial mismatched application.

## Decision procedure

Decode all operations before opening staging. Validate both sides of a rename, reject path aliases, then apply once to a disposable index. Compare staged paths with the operation set. Discard the private index on partial application.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    PatchConflict,
}
struct Facts {
    source_permitted: bool,
    target_permitted: bool,
    modes_permitted: bool,
    expected_preimage: [u8; 32],
    observed_preimage: [u8; 32],
    complete_apply: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.source_permitted {
        return Err(Stop::Denied);
    }
    if !x.target_permitted {
        return Err(Stop::Denied);
    }
    if !x.modes_permitted {
        return Err(Stop::Denied);
    }
    if x.expected_preimage != x.observed_preimage {
        return Err(Stop::PatchConflict);
    }
    if !x.complete_apply {
        return Err(Stop::PatchConflict);
    }
    Ok(())
}

#[test]
fn engineering_implementation_patching() {
    let ok = Facts {
        source_permitted: true,
        target_permitted: true,
        modes_permitted: true,
        expected_preimage: [1; 32],
        observed_preimage: [1; 32],
        complete_apply: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            source_permitted: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            target_permitted: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            modes_permitted: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_preimage: [2; 32],
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
    assert_eq!(
        check(&Facts {
            complete_apply: false,
            ..ok
        }),
        Err(Stop::PatchConflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-PATCHING-T01.** Rename across unauthorized boundary fails atomically.
