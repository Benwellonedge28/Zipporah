# Debugging service boundary

**ZIP-DEBUGGING-LIB-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/lib.rs`

## Boundary and inputs

Declare the [Debugging modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed observations, scoped sessions and qualified diagnosis ports. Keep direct debugger command transport, raw process handles and mutation constructors internal.

## Behavior and failure handling

Use Foundation, Terminal, Source Analysis and Verification as approved first-party dependencies. Compose effect authority and process ownership through enrolled interfaces. Read-only evidence analysis runs without launch, attachment or write permission. Import and DTO construction invoke no debugger.

## Acceptance

**ZIP-DEBUGGING-LIB-T01.** Compile a synthetic evidence reader without adapters initialized. Verify it can inspect authorized diagnostics but cannot access raw launch or attach constructors.
