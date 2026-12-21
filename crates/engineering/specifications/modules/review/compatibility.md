# Compatibility change review

**ZIP-ENGINEERING-REVIEW-COMPATIBILITY-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/review/compatibility.rs`

## Required implementation behavior

Evaluate versions, data migration and downgrade paths under reviewed consumer profiles. Require actual fixture compatibility evidence.

## Decision procedure

Exercise old readers against the new required fields and new readers against retained records. Compare semantics as well as decoding. Preserve incompatibility when a mandatory field changes meaning even if both parsers accept it.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Stale,
    Conflict,
    Incomplete,
}
struct Facts {
    expected_consumer_profiles: [u8; 32],
    observed_consumer_profiles: [u8; 32],
    wire_compatible: bool,
    migration_verified: bool,
    rollback_verified: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_consumer_profiles != x.observed_consumer_profiles {
        return Err(Stop::Stale);
    }
    if !x.wire_compatible {
        return Err(Stop::Conflict);
    }
    if !x.migration_verified {
        return Err(Stop::Incomplete);
    }
    if !x.rollback_verified {
        return Err(Stop::Incomplete);
    }
    Ok(())
}

#[test]
fn engineering_review_compatibility() {
    let ok = Facts {
        expected_consumer_profiles: [1; 32],
        observed_consumer_profiles: [1; 32],
        wire_compatible: true,
        migration_verified: true,
        rollback_verified: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_consumer_profiles: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            wire_compatible: false,
            ..ok
        }),
        Err(Stop::Conflict)
    );
    assert_eq!(
        check(&Facts {
            migration_verified: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            rollback_verified: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-REVIEW-COMPATIBILITY-T01.** Changed mandatory wire semantics cannot pass as backward compatible.
