# Pinned candidate generation

**ZIP-ENGINEERING-IMPLEMENTATION-GENERATION-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/generation.rs`

## Required implementation behavior

Use approved requirements, instruction bundle and scope to stage candidate changes. Record tool provenance and unresolved assumptions.

## Decision procedure

Resolve intended paths against the approved list before invoking a generator. Collect proposed bytes privately. Compare emitted paths again and record generator identity, inputs and unanswered assumptions. No stage write on extra output.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    Stale,
    Incomplete,
    Blocked,
}
struct Facts {
    all_paths: bool,
    expected_instruction_bundle: [u8; 32],
    observed_instruction_bundle: [u8; 32],
    expected_requirements: [u8; 32],
    observed_requirements: [u8; 32],
    tool_pinned: bool,
    assumptions_resolved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.all_paths {
        return Err(Stop::Denied);
    }
    if x.expected_instruction_bundle != x.observed_instruction_bundle {
        return Err(Stop::Stale);
    }
    if x.expected_requirements != x.observed_requirements {
        return Err(Stop::Stale);
    }
    if !x.tool_pinned {
        return Err(Stop::Incomplete);
    }
    if !x.assumptions_resolved {
        return Err(Stop::Blocked);
    }
    Ok(())
}

#[test]
fn engineering_implementation_generation() {
    let ok = Facts {
        all_paths: true,
        expected_instruction_bundle: [1; 32],
        observed_instruction_bundle: [1; 32],
        expected_requirements: [1; 32],
        observed_requirements: [1; 32],
        tool_pinned: true,
        assumptions_resolved: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            all_paths: false,
            ..ok
        }),
        Err(Stop::Denied)
    );
    assert_eq!(
        check(&Facts {
            observed_instruction_bundle: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            observed_requirements: [2; 32],
            ..ok
        }),
        Err(Stop::Stale)
    );
    assert_eq!(
        check(&Facts {
            tool_pinned: false,
            ..ok
        }),
        Err(Stop::Incomplete)
    );
    assert_eq!(
        check(&Facts {
            assumptions_resolved: false,
            ..ok
        }),
        Err(Stop::Blocked)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-GENERATION-T01.** Out-of-scope candidate is blocked before write.
