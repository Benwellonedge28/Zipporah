# Typed assertion outcomes

**ZIP-TESTING-ASSERTIONS-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/assertions.rs`

## Boundary and inputs

Define a typed assertion with observed and expected operands, comparator edition, required units and declared tolerance. Bind the operands to exact candidate and fixture. Distinguish verified mismatch from missing or malformed evidence. An exception to strict equality exists only where the test plan explicitly defines it.

## Behavior and failure handling

Validate comparator type and units before evaluating. Do not turn unknown values into zeros or coerce incomparable kinds. Preserve a scoped redacted difference and bounded evidence reference. A result without a qualified observation cannot qualify an assertion.

## Acceptance

**ZIP-TESTING-ASSERTIONS-T01.** Evaluate equal, out-of-tolerance and wrong-unit values. Only the intended match passes. Confirm a missing observation remains blocked rather than assumed to satisfy the bound.
