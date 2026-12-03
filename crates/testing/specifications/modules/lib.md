# Testing service boundary

**ZIP-TESTING-LIB-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/lib.rs`

## Boundary and inputs

Declare the [Testing modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed plans, discovery, bounded execution observations and evidence-based result classifiers. Keep unchecked runner and report constructors private.

## Behavior and failure handling

Use Foundation, Terminal, Compilation and Verification as approved first-party dependencies. Wire runtime and fixture services through qualified ports without new reverse edges. Linking or constructing a plan does not open a sandbox or run any test.

## Acceptance

**ZIP-TESTING-LIB-T01.** Compile a synthetic downstream plan constructor without starting services. Verify callers cannot create a trusted passing observation from unstructured output.
