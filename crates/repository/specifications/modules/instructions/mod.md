# Instruction resolution boundary

**ZIP-REPOSITORY-INSTRUCTIONS-MOD-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/instructions/mod.rs`

## Required implementation behavior

Expose discovery, parsing, hierarchy, precedence and validation as separate steps under immutable revision. None gains external effect authority.

## Decision procedure

Collect old and new paths, enumerate ancestors shallow to deep at the pin and distinguish confirmed absence from read failure. Parse all applicable files before applying precedence. Hash the ordered bundle and ignore unrelated branch movement.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    StaleRevision,
    InstructionsIncomplete,
    InstructionConflict,
}
struct Facts {
    expected_base: [u8; 32],
    observed_base: [u8; 32],
    all_paths_covered: bool,
    parsed: bool,
    precedence_resolved: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if x.expected_base != x.observed_base {
        return Err(Stop::StaleRevision);
    }
    if !x.all_paths_covered {
        return Err(Stop::InstructionsIncomplete);
    }
    if !x.parsed {
        return Err(Stop::InstructionsIncomplete);
    }
    if !x.precedence_resolved {
        return Err(Stop::InstructionConflict);
    }
    Ok(())
}

#[test]
fn repository_instructions_mod() {
    let ok = Facts {
        expected_base: [1; 32],
        observed_base: [1; 32],
        all_paths_covered: true,
        parsed: true,
        precedence_resolved: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            observed_base: [2; 32],
            ..ok
        }),
        Err(Stop::StaleRevision)
    );
    assert_eq!(
        check(&Facts {
            all_paths_covered: false,
            ..ok
        }),
        Err(Stop::InstructionsIncomplete)
    );
    assert_eq!(
        check(&Facts {
            parsed: false,
            ..ok
        }),
        Err(Stop::InstructionsIncomplete)
    );
    assert_eq!(
        check(&Facts {
            precedence_resolved: false,
            ..ok
        }),
        Err(Stop::InstructionConflict)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-INSTRUCTIONS-MOD-T01.** Pinned instruction bundle remains stable across unrelated branch movement.
