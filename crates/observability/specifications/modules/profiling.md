# Explicit resource profiling

**ZIP-OBSERVABILITY-PROFILING-001 · v1.0 · Owner:** Observability maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/observability/src/profiling.rs`

## Required implementation behavior

Run approved measured workload under sandbox/budget and collect redacted platform/executable identity. Profiling requires separate scope where it reads sensitive state.

## Local decision v1

Use a process generation handle rather than a reusable PID. End collection on deadline or generation change and release the sandbox lease.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `sample`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn sample(approved: u64, process: u64, sandbox: bool, remain_ms: u64) -> bool {
    approved == process && sandbox && remain_ms > 0
}
#[test]
fn example() {
    assert_eq!(sample(7, 7, true, 1), true);
    assert_eq!(sample(7, 8, true, 1), false);
}
```

## Acceptance

**ZIP-OBSERVABILITY-PROFILING-T01.** Unapproved target process cannot be profiled.
