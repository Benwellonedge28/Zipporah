# Model manifest signature

**ZIP-MODELS-SIGNATURE-001 · v1.0 · Owner:** Models maintainers. **Maturity:** D4 candidate for the decision below. Integration and independent review remain open.

**Planned source:** `crates/models/src/signature.rs`

## Required implementation behavior

Verify trusted key, domain, exact bytes and required signer policy. Failed or absent signature under mandatory policy is denied.

## Decision and ownership

Use the approved verifier port with the original manifest bytes, purpose and signer policy revision. A missing optional signature remains explicitly unsigned. A rejected signature cannot be downgraded to absence.

Apply the [component decision rules](../../DESIGN.md#decision-rules) before acting on the result. The local enum records the first matching branch. The executable examples use synthetic observations.

```rust
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Decision {
    Trusted,
    MissingSignature,
    Unsigned,
    Untrusted,
}
pub(crate) fn trust(
    mandatory: bool,
    present: bool,
    key_trusted: bool,
    domain_matches: bool,
    bytes_verified: bool,
) -> Decision {
    if !present && mandatory {
        return Decision::MissingSignature;
    }
    if !present {
        return Decision::Unsigned;
    }
    if !key_trusted || !domain_matches || !bytes_verified {
        return Decision::Untrusted;
    }
    Decision::Trusted
}
#[test]
fn check_trust() {
    assert_eq!(trust(true, true, true, true, true), Decision::Trusted);
    assert_eq!(trust(true, true, true, true, false), Decision::Untrusted);
    assert_eq!(
        trust(true, false, false, false, false),
        Decision::MissingSignature
    );
}
```

## Acceptance

**ZIP-MODELS-SIGNATURE-T01.** Valid signature for another manifest does not authorize current weights.
