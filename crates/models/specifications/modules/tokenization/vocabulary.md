# Vocabulary integrity

**ZIP-MODELS-TOKENIZATION-VOCABULARY-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/tokenization/vocabulary.rs`

## Required implementation behavior

Validate token IDs, duplicates, special tokens and bound size before use. Map unknown tokens only when manifest declares behavior.

## Decision and ownership

Validate unique bounded IDs and required reserved entries before constructing the reverse index. Reject conflicting special roles. Permit unknown-token substitution only with an explicit manifest mapping.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Bind,
    Budget,
    Duplicate,
    MissingSpecial,
}
pub(crate) fn vocabulary(
    unique_ids: bool,
    mandatory_present: bool,
    count: u64,
    cap: u64,
) -> Decision {
    if count == 0 || count > cap {
        return Decision::Budget;
    }
    if !unique_ids {
        return Decision::Duplicate;
    }
    if !mandatory_present {
        return Decision::MissingSpecial;
    }
    Decision::Bind
}
#[test]
fn check_vocabulary() {
    assert_eq!(vocabulary(true, true, 4, 4), Decision::Bind);
    assert_eq!(vocabulary(false, true, 4, 4), Decision::Duplicate);
    assert_eq!(vocabulary(true, false, 4, 4), Decision::MissingSpecial);
}
```

## Acceptance

**ZIP-MODELS-TOKENIZATION-VOCABULARY-T01.** Duplicate or missing mandatory special token blocks load.
