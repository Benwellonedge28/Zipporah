# Compilation boundary

**ZIP-COMPILATION-LIB-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/lib.rs`

## Boundary and inputs

Declare the [Compilation modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed plans, stage receipts and scoped artifact references. Keep direct launcher access, raw cache mutation and unqualified compiler constructors private.

## Behavior and failure handling

Use Foundation, Terminal, Resources and Repository as the approved edges. Enroll qualified adapter and storage ports via composition. Linking and constructing a plan perform no filesystem mutation, compilation or network work. A build begins only through the verified owning service.

## Acceptance

**ZIP-COMPILATION-LIB-T01.** Compile a synthetic downstream plan reader with no services initialized. Verify construction performs no effects and callers cannot construct a verified artifact receipt from a path string.
