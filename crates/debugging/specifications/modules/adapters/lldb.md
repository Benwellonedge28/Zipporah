# Qualified LLDB adapter

**ZIP-DEBUGGING-ADAPTERS-LLDB-001 · v1.2 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/lldb.rs`

## Boundary and inputs

Match the enrolled debugger identity and edition, selected target profile and ABI, exact candidate build and qualified symbols. Use a declared capability map for permitted observations and suspension/stop behavior. Bind adapter choice and evidence to one approved local debug session.

## Behavior and failure handling

Do not substitute stale binaries or symbols for a new target. Unavailable required capabilities block before execution. Preserve bounded trace evidence separately from verified session outcome. Request cancellation through the qualified supervision path.

## Exact target and symbol binding

Bind debugger, binary, ABI profile, symbol edition and owned stop event in the adapter selection. Pin the capability evidence required for each requested read-only observation. Use the qualified adapter interface and keep diagnostics and execution state separate.

Report unsupported operations, symbol mapping mismatch and unavailable observations distinctly. Verify snapshot generation at publication and retain the qualified redacted prefix after cancellation. The owning session remains the authority for stop and settlement.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for target, symbol and stopped-event fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-LLDB-T01.** Provide an otherwise compatible adapter with symbols from the wrong target profile. Verify it cannot resolve those frames or use the older capability binding.

**ZIP-DEBUGGING-ADAPTERS-LLDB-T02.** Change the stop-event generation while keeping the correct binary and symbols. Verify old observations cannot qualify the new snapshot.
