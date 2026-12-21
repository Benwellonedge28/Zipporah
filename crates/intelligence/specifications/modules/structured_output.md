# Bounded strict output validation

**ZIP-INTELLIGENCE-STRUCTURED-OUTPUT-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/structured_output.rs`

## Required implementation behavior

Decode complete output against versioned schema under byte/depth limits; separate syntactic and semantic failure, no silent defaults on required fields.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait StructuredOutputDecision { fn accept(&self, schema: Key, bytes: u64, depth: u64, max_depth: u64, syntax_ok: bool, present: u64, required: u64) -> core::result::Result<Key, Fault>; }`

Require a terminal stream, charge byte and nesting limits during a single strict decode, reject duplicate fields, then verify required field bits and constraints. Return the schema key only for conforming data.

## Acceptance

**ZIP-INTELLIGENCE-STRUCTURED-OUTPUT-T01.** Valid JSON with a missing required field fails.

A valid object with field bit 1 and required bits 3 yields InvalidOutput. Crossing max depth yields Limit.

Isolated predicate example for this fixture

```rust
#[test]
fn structured_output_case() {
    let valid = |syntax: bool, fields: u64| syntax && fields & 3 == 3;
    assert!(!valid(true, 1));
}
```
