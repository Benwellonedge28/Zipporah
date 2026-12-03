# Comparable performance fixtures

**ZIP-TESTING-PERFORMANCE-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/performance.rs`

## Boundary and inputs

Pin benchmark workload, candidate, target, toolchain, instrument, configuration and comparison policy. Record approved warmup and measurement windows, actual sampled units and resolved resource envelope. Keep bounded raw references and execution validity.

## Behavior and failure handling

Compare only equivalent or explicitly qualified environments and report uncertainty, incomplete observations and unavailable baselines. Apply thresholds solely from the reviewed test plan. A different hardware or runtime class without a qualified mapping yields no direct regression conclusion.

## Measurement identity and gate

Pin metric, unit, workload, instrument and profile editions, warmup policy, sample validity rule and comparison method before measurement. Bind inference to admitted resource class, actual fixture and runner receipts. Retain sample counts and uncertainty under the approved method.

Separate raw measurements, qualified comparison and threshold assessment. Partial samples or incompatible units and environments cannot satisfy the measurement gate. Preserve environment and instrumentation differences in the report without assigning an observed regression to incomparable runs.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for sampling validity and comparable environment fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-PERFORMANCE-T01` | Use two qualified synthetic sample sets in the same unit and profile. Repeat with identical numbers under a different unqualified profile. | Allow the first comparison under its pinned policy. The changed profile is incomparable, with no threshold verdict. |
| `ZIP-TESTING-PERFORMANCE-T02` | Supply equal numbers in different units, then interrupt a separate run after recording one qualified sample. | Unit mismatch blocks comparison. Report the interrupted run as incomplete and retain its observed sample. |

## Acceptance

**ZIP-TESTING-PERFORMANCE-T01.** Compare equivalent synthetic measurements and then change the hardware/profile reference. Verify the second comparison reports noncomparable and does not invent a regression or pass.

**ZIP-TESTING-PERFORMANCE-T02.** Use numerically equal observations in incompatible units and verify no comparison. Interrupt a sampling run and verify actual observations remain visible with incomplete status.
