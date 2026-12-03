# Compilation boundary

**ZIP-COMPILATION-LIB-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/lib.rs`

## Boundary and inputs

Declare the [Compilation modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed plans, stage receipts and scoped artifact references. Keep direct launcher access, raw cache mutation and unqualified compiler constructors private.

## Behavior and failure handling

Use Foundation, Terminal, Resources and Repository as the approved edges. Enroll qualified adapter and storage ports via composition. Linking and constructing a plan perform no filesystem mutation, compilation or network work. A build begins only through the verified owning service.

## Public plan and dispatch surfaces

Expose plan inputs and read-only result projections independently of the composed build service. Represent a verified stage or artifact with a crate-controlled constructor and getters for its exact binding. Deserialized values enter as unchecked plan or evidence inputs until [qualification](verification.md) succeeds. The composed service alone can route an authorized plan into [compiler dispatch](compiler.md). Version durable records and reject unsupported required fields before the plan reaches the service.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for downstream API visibility and unqualified record handling and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-LIB-T01.** Compile a synthetic downstream plan reader with no services initialized. Verify construction performs no effects and callers cannot construct a verified artifact receipt from a path string.

**ZIP-COMPILATION-LIB-T02.** Load a syntactically valid serialized artifact reference without the owning observation and verify it cannot promote an entry.
