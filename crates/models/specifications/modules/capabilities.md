# Model capability advertisement

**ZIP-MODELS-CAPABILITIES-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/capabilities.rs`

## Required implementation behavior

Expose qualified modality, token window, tokenizer/version and safe resource assumptions. Unknown advertised metadata remains unqualified.

## Decision and ownership

Intersect measured adapter and manifest features per modality and tokenizer version. Report the lesser verified token ceiling and the greater measured minimum memory. Suppress unobserved vision claims.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Qualified,
    Unqualified,
    Mismatch,
    UnknownLimit,
}
pub(crate) fn advertise(
    declared: bool,
    observed: bool,
    same_tokenizer: bool,
    context_tokens: u64,
) -> Decision {
    if !declared || !observed {
        return Decision::Unqualified;
    }
    if !same_tokenizer {
        return Decision::Mismatch;
    }
    if context_tokens == 0 {
        return Decision::UnknownLimit;
    }
    Decision::Qualified
}
#[test]
fn check_advertise() {
    assert_eq!(advertise(true, true, true, 8), Decision::Qualified);
    assert_eq!(advertise(true, false, true, 8), Decision::Unqualified);
}
```

## Acceptance

**ZIP-MODELS-CAPABILITIES-T01.** Claimed vision in manifest without adapter support is not advertised as usable.
