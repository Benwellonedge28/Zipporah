# Actual test evidence report

**ZIP-TESTING-REPORTING-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/reporting.rs`

## Boundary and inputs

Project authorized durable outcomes by exact candidate and approved suite. Include actual executed case counts, immutable report references, incomplete coverage, skipped cases and each confirmed failure. Label unsupported, unknown and unavailable observations explicitly. Bound pagination and visible detail.

## Behavior and failure handling

Aggregate mandatory gates only from current qualifying case results. No output at all, an unreadable report or a missing case remains blocked. Render summaries without raw secrets and retain comparability and environment provenance. A report cannot create new test outcomes.

## Acceptance

**ZIP-TESTING-REPORTING-T01.** Build a report with a missing runner, one flaky case and one passed test. Verify each state remains visible and none turns absent evidence into a pass.
