# Bounded stack observations

**ZIP-DEBUGGING-STACK-TRACE-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/stack_trace.rs`

## Boundary and inputs

Read a bounded ordered frame sequence from the verified owned application session. Bind exact binary and symbol edition, candidate, event identity and mapping scope. Resolve only qualified symbols and authorized source positions. Keep frame count and display budgets independent.

## Behavior and failure handling

Report unresolved, truncated and unavailable frames explicitly. Do not infer a source file from incompatible symbols or a display string. Store redacted observations as inputs to later analysis. A stack trace cannot establish attachment authority or complete execution history.

## Acceptance

**ZIP-DEBUGGING-STACK-TRACE-T01.** Resolve one synthetic known frame and one unknown one under exact binary scope. Preserve unknown attribution. Swap symbol revision and confirm the older mapping is rejected.
