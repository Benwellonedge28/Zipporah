# Repository service facade

**ZIP-REPOSITORY-LIB-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/lib.rs`

## Required implementation behavior

Expose snapshots, instructions, staged diffs and qualified provider ports. Compose filesystem, terminal and governance at startup. No hidden remote access.

## Decision procedure

Construct a facade from supplied capability descriptors with no process or network calls. Resolve only ports required for a requested operation. The full Git operation tested here needs all three. A metadata-only import needs none.

Apply the [component decision rules](../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    UnsupportedCapability,
}
struct Facts {
    scope_bound: bool,
    rooted_port: bool,
    command_port: bool,
    governance_port: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.scope_bound {
        return Err(Stop::ScopeDenied);
    }
    if !x.rooted_port {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.command_port {
        return Err(Stop::UnsupportedCapability);
    }
    if !x.governance_port {
        return Err(Stop::UnsupportedCapability);
    }
    Ok(())
}

#[test]
fn repository_lib() {
    let ok = Facts {
        scope_bound: true,
        rooted_port: true,
        command_port: true,
        governance_port: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            scope_bound: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            rooted_port: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            command_port: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
    assert_eq!(
        check(&Facts {
            governance_port: false,
            ..ok
        }),
        Err(Stop::UnsupportedCapability)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-LIB-T01.** Link facade without network or installed Git and report unsupported adapter when invoked.
