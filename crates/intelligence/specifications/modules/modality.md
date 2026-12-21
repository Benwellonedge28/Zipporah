# Typed content modalities

**ZIP-INTELLIGENCE-MODALITY-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/modality.rs`

## Required implementation behavior

Tag input/output modality, MIME and scoped artifact references. Validate availability and admitted sizes without decoding heavyweight content prematurely.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ModalityDecision { fn admit(&self, artifact: Key, mime: Key, supported: &[Key], bytes: u64) -> core::result::Result<Key, Fault>; }`

Validate scoped artifact metadata and declared modality before decoding. Check MIME membership and the admitted decoded size. Return the original artifact handle. Incompatibility yields NoRoute.

## Acceptance

**ZIP-INTELLIGENCE-MODALITY-T01.** Unsupported modality rejected before provider call.

Give image MIME to a text-only set. Expect NoRoute with no provider invocation or decode.

Isolated predicate example for this fixture

```rust
#[test]
fn modality_case() {
    assert!(!["text/plain"].contains(&"image/png"));
}
```
