# Qualified LLDB adapter

**ZIP-DEBUGGING-ADAPTERS-LLDB-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/lldb.rs`

## Boundary and inputs

Match the enrolled debugger identity and edition, selected target profile and ABI, exact candidate build and qualified symbols. Use a declared capability map for permitted observations and suspension/stop behavior. Bind adapter choice and evidence to one approved local debug session.

## Behavior and failure handling

Do not substitute stale binaries or symbols for a new target. Unavailable required capabilities block before execution. Preserve bounded trace evidence separately from verified session outcome. Request cancellation through the qualified supervision path.

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-LLDB-T01.** Provide an otherwise compatible adapter with symbols from the wrong target profile. Verify it cannot resolve those frames or use the older capability binding.
