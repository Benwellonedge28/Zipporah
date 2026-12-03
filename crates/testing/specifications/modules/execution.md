# Supervised execution and results

**ZIP-TESTING-EXECUTION-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/execution.rs`

## Boundary and inputs

Accept an authorized pinned TestPlan naming fixture, candidate, runner, epoch, expected reports, isolation and resolved resources. Confirm inputs and containment before launch, record intent first, and use Terminal supervision for execution. Collect bounded raw redacted observations and a normalized report.

## Behavior and failure handling

Bind each result to actual runner receipt and test identity. Report timeout, cancellation, partial report, assertion failure and unknown effect distinctly. Do not retry until all required cleanup and foreign effects settle. A successful status cannot replace a missing mandatory report.

## Acceptance

**ZIP-TESTING-EXECUTION-T01.** Compare a fixture that exits with an assertion failure with one that times out. Persist distinct receipts, and verify each retains cleanup state and neither is reported as passed.
