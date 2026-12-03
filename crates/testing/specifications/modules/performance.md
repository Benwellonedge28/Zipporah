# Comparable performance fixtures

**ZIP-TESTING-PERFORMANCE-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/performance.rs`

## Boundary and inputs

Pin benchmark workload, candidate, target, toolchain, instrument, configuration and comparison policy. Record approved warmup and measurement windows, actual sampled units and resolved resource envelope. Keep bounded raw references and execution validity.

## Behavior and failure handling

Compare only equivalent or explicitly qualified environments and report uncertainty, incomplete observations and unavailable baselines. Apply thresholds solely from the reviewed test plan. A different hardware or runtime class without a qualified mapping yields no direct regression conclusion.

## Acceptance

**ZIP-TESTING-PERFORMANCE-T01.** Compare equivalent synthetic measurements and then change the hardware/profile reference. Verify the second comparison reports noncomparable and does not invent a regression or pass.
