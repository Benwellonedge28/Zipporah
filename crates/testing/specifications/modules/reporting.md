# Actual test evidence report

**ZIP-TESTING-REPORTING-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/reporting.rs`

## Boundary and inputs

Project authorized durable outcomes by exact candidate and approved suite. Include actual executed case counts, immutable report references, incomplete coverage, skipped cases and each confirmed failure. Label unsupported, unknown and unavailable observations explicitly. Bound pagination and visible detail.

## Behavior and failure handling

Aggregate mandatory gates only from current qualifying case results. No output at all, an unreadable report or a missing case remains blocked. Render summaries without raw secrets and retain comparability and environment provenance. A report cannot create new test outcomes.

## Projection rules

Read a pinned plan and immutable attempt records under one authorized view. Include required and optional cases by canonical suite and case ID, and sort attempts by their recorded ordinal. Count unique accepted attempts by exact key; replays never increase counts. Separate scope exclusion and report unavailability from an executed failure.

Emit both case and attempt totals. A case qualifies only under its approved case revision and retry policy. A missing or skipped mandatory case blocks the corresponding gate. Known mandatory failure remains visible alongside blocked observations. Coverage and timing remain separate measurements. An identical report projection under a pinned view is reproducible regardless of arrival order.

Bind continuation to the candidate, report generation, filter and last returned canonical key. A stale or foreign continuation fails before disclosure. Report generation does not alter attempt records. Record projections using redacted evidence references. If data changes during an unpinned read, require a fresh view rather than mixing revisions.

## Snapshot pagination and acceptance summary

Pin the plan digest, candidate, policy and one authorized view of current qualified attempt snapshots. A late result or cleanup receipt creates a new view. A continuation tied to the prior view may resume that exact projection if it remains accessible, or return a typed stale view. It cannot continue against the new view. Recheck current disclosure scope before returning any page. Bind the continuation to the canonical ordering and filter so it cannot change which rows are traversed.

Reduce mandatory results from the full pinned view before page projection. A verified current mandatory failure remains a failure while missing mandatory cases also stay visible. With no verified failure, unavailable or incomplete mandatory evidence blocks the aggregate. Returning fewer rows due to a page size or output budget does not alter the aggregate, and a partial view without an established full aggregate cannot compute a pass. Count each attempt once from its qualified snapshot and preserve historical snapshots as references.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-REPORTING-T01` | Create a report view with one absent runner, one flaky case and one passed case. Change the evidence revision after returning page one. | Keep all dispositions distinct. The old cursor returns the authorized pinned view or rejects as stale. It never mixes revisions. |

## Acceptance

**ZIP-TESTING-REPORTING-T01.** Build a report with a missing runner, one flaky case and one passed test. Verify each state remains visible and none turns absent evidence into a pass. Change the evidence view between pages and verify the original continuation cannot mix revisions.
