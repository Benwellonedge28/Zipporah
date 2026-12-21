# Model format dispatch

**ZIP-MODELS-FORMATS-MOD-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/formats/mod.rs`

## Required implementation behavior

Select a qualified parser by manifest format and known version. Reject unsupported formats before treating bytes as tensors.

## Decision and ownership

Use manifest format and schema revision as the dispatch key. Compare bounded identifying metadata with the declaration. Never select by extension or retry another parser after a validation failure.

Apply the [component decision rules](../../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Dispatch,
    UnsupportedFormat,
    Mismatch,
}
pub(crate) fn parser(
    declared: bool,
    version_known: bool,
    header_matches: bool,
    parser_qualified: bool,
) -> Decision {
    if !declared || !version_known || !parser_qualified {
        return Decision::UnsupportedFormat;
    }
    if !header_matches {
        return Decision::Mismatch;
    }
    Decision::Dispatch
}
#[test]
fn check_parser() {
    assert_eq!(parser(true, true, true, true), Decision::Dispatch);
    assert_eq!(parser(false, true, true, true), Decision::UnsupportedFormat);
}
```

## Acceptance

**ZIP-MODELS-FORMATS-MOD-T01.** File extension alone cannot select parser.
