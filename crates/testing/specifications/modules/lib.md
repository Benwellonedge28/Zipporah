# Testing service boundary

**ZIP-TESTING-LIB-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/lib.rs`

## Boundary and inputs

Declare the [Testing modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed plans, discovery, bounded execution observations and evidence-based result classifiers. Keep unchecked runner and report constructors private.

## Behavior and failure handling

Use Foundation, Terminal, Compilation and Verification as approved first-party dependencies. Wire runtime and fixture services through qualified ports without new reverse edges. Linking or constructing a plan does not open a sandbox or run any test.

## Consumer and runner interfaces

Expose plan input and result projection types without runner initialization. Discovery and [suite composition](test_suite.md) return plan data. Ordered fixtures and terminal process controls remain behind the composed execution service. Keep trusted result construction internal to [results](results.md), even when the caller supplies a report artifact. A report representation must pass the pinned parser and match an observed attempt before it can participate in a gate.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for downstream interface visibility and runner report ownership and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-LIB-T01.** Compile a synthetic downstream plan constructor without starting services. Verify callers cannot create a trusted passing observation from unstructured output.

**ZIP-TESTING-LIB-T02.** Deserialize a plan with a valid format but a foreign candidate reference and verify scope validation prevents application to the current candidate.
