# Observed debugging evidence

**ZIP-DEBUGGING-REPORTING-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/reporting.rs`

## Boundary and inputs

Summarize actual executions for exact candidate and allowed scope, including reproduced, nonreproduced, failed, unavailable and not-run observations. Attach measured confidence basis, conflicting evidence, environment and pending cleanup where applicable. Bound the report and exclude raw secrets.

## Behavior and failure handling

A missing run or result never becomes pass or confirmed cause. Keep proposed repair, observed effect and verified acceptance independently labeled. Include source references and earlier unsuccessful attempts instead of replacing them with a favorable iteration.

## Acceptance

**ZIP-DEBUGGING-REPORTING-T01.** Generate a report before executing a planned reproduction and after one unavailable attempt. The first is not run. The second explicitly names unavailable evidence and no verified cause.
