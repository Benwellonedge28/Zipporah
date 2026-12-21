# Repository provider routing

**ZIP-PROVIDERS-REPOSITORIES-MOD-001 · v1.0 · Owner:** Providers maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/providers/src/repositories/mod.rs`

## Required implementation behavior

Match stable repo ID, pin and operation-specific capability, negotiate scope and version separately from effect authority.

## Decision and ownership

Check immutable repository ID and ref pin. Compare grant scope again immediately before sending.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Prepare,
    Mismatch,
    Denied,
    Unsupported,
}
pub(crate) fn scope(
    repo_matches: bool,
    version_ok: bool,
    write_requested: bool,
    write_allowed: bool,
) -> Decision {
    if !repo_matches {
        return Decision::Mismatch;
    }
    if write_requested && !write_allowed {
        return Decision::Denied;
    }
    if !version_ok {
        return Decision::Unsupported;
    }
    Decision::Prepare
}
#[test]
fn check_scope() {
    assert_eq!(scope(true, true, true, true), Decision::Prepare);
    assert_eq!(scope(true, true, true, false), Decision::Denied);
}
```

## Acceptance

**ZIP-PROVIDERS-REPOSITORIES-MOD-T01.** Provider registry read cannot push.
