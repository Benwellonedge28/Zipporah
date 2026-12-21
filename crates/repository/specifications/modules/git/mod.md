# Restricted Git execution port

**ZIP-REPOSITORY-GIT-MOD-001 · v1.0 · Owner:** Repository maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/repository/src/git/mod.rs`

## Required implementation behavior

Construct structured argv and bounded environment, disable inherited terminal prompts, hooks and unapproved config or credentials. Use authorized executable and isolated workspace root.

## Decision procedure

Build a fixed subcommand vector with explicit option termination and literal pathspec semantics. Start from an empty environment, neutralize hooks, prompts, filters and inherited helpers, then inject only approved settings. Test a space and shell metacharacter as one operand.

Apply the [component decision rules](../../../DESIGN.md) before constructing these private inputs. Evaluate guards in source order. The fixture changes one observation at a time and requires the indicated first failure.

```rust
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    ScopeDenied,
    InvalidPath,
    BudgetExceeded,
}
struct Facts {
    executable_pinned: bool,
    environment_clean: bool,
    literal_operands: bool,
    output_bounded: bool,
}
fn check(x: &Facts) -> Result<(), Stop> {
    if !x.executable_pinned {
        return Err(Stop::ScopeDenied);
    }
    if !x.environment_clean {
        return Err(Stop::ScopeDenied);
    }
    if !x.literal_operands {
        return Err(Stop::InvalidPath);
    }
    if !x.output_bounded {
        return Err(Stop::BudgetExceeded);
    }
    Ok(())
}

#[test]
fn repository_git_mod() {
    let ok = Facts {
        executable_pinned: true,
        environment_clean: true,
        literal_operands: true,
        output_bounded: true,
    };
    assert_eq!(check(&ok), Ok(()));
    assert_eq!(
        check(&Facts {
            executable_pinned: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            environment_clean: false,
            ..ok
        }),
        Err(Stop::ScopeDenied)
    );
    assert_eq!(
        check(&Facts {
            literal_operands: false,
            ..ok
        }),
        Err(Stop::InvalidPath)
    );
    assert_eq!(
        check(&Facts {
            output_bounded: false,
            ..ok
        }),
        Err(Stop::BudgetExceeded)
    );
}
```

## Acceptance

**ZIP-REPOSITORY-GIT-MOD-T01.** Special characters in path are literal argv data and cannot trigger extra command execution.
