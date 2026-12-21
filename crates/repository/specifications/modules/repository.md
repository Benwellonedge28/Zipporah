# Stable repository identity

**ZIP-REPOSITORY-REPOSITORY-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/repository.rs`

## Required implementation behavior

Bind local registered ID or provider immutable repo ID with owner/repository location and supported revision algorithm. Rename updates display location without changing identity.

## Decision procedure

Resolve display location separately from registered identity. Compare immutable provider and repository keys before updating any cached location. A renamed repository keeps its identity while a different project at the old path requires new authorization.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    UnsupportedCapability,
}
struct Facts {
    access_live: bool,
    expected_instance: [u8; 32],
    observed_instance: [u8; 32],
    expected_stable_id: [u8; 32],
    observed_stable_id: [u8; 32],
    algorithm_supported: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.access_live {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_instance != x.observed_instance {
        return Err(Stop::ScopeDenied);
    }
    if x.expected_stable_id != x.observed_stable_id {
        return Err(Stop::ScopeDenied);
    }
    if !x.algorithm_supported {
        return Err(Stop::UnsupportedCapability);
    }
    Ok(())
}

#[test]
fn repository_repository() {
    let ok = Facts {
        access_live: true,
        expected_instance: [1; 32],
        observed_instance: [1; 32],
        expected_stable_id: [1; 32],
        observed_stable_id: [1; 32],
        algorithm_supported: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            access_live: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_instance: [2; 32],
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            observed_stable_id: [2; 32],
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            algorithm_supported: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-REPOSITORY-T01.** Remote name reuse with new provider ID fails authorization.
