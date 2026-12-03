# Observed debugging evidence

**ZIP-DEBUGGING-REPORTING-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/reporting.rs`

## Boundary and inputs

Summarize actual executions for exact candidate and allowed scope, including reproduced, nonreproduced, failed, unavailable and not-run observations. Attach measured confidence basis, conflicting evidence, environment and pending cleanup where applicable. Bound the report and exclude raw secrets.

## Behavior and failure handling

A missing run or result never becomes pass or confirmed cause. Keep proposed repair, observed effect and verified acceptance independently labeled. Include source references and earlier unsuccessful attempts instead of replacing them with a favorable iteration.

## Report projection and recovery

Generate a versioned projection from an immutable session revision and record its candidate, comparison plan, authority scope, evidence cutoff and redaction policy revision. Report each attempt by stable identity and keep execution, reproduction, cause assessment, validation and cleanup as separate fields. Use plan order and attempt identity for stable output. Reference redacted evidence and its verified provenance. A newer observation produces a new projection, leaving the earlier report readable.

| Evidence available for the planned action | Report treatment |
| --- | --- |
| No attempt started | Not run |
| Qualified comparable result matches the pinned signature | Reproduced |
| Qualified complete comparable result lacks the pinned signature | Not reproduced |
| Attempt admitted but dependency or comparable observation unavailable | Unavailable, with reason |
| Owning receipt verifies failure or timeout | Record actual terminal disposition and any qualified comparison outcome |

Surface partial results and outstanding obligations with their owning module, original attempt reference and current recovery disposition. Keep unverified repairs labeled proposed and accept validation only from [validation](validation.md) for the exact candidate. Apply the resolved output budget with an explicit partial marker and verified continuation reference when available. Redaction failure blocks disclosure. The report performs no retry or reconciliation.

## Stable disclosure across report pages

Bind each view and continuation to the session revision, attempt scope, comparison plan, evidence cutoff, policy edition and canonical output position. Revalidate disclosure authority on continuation. A different view must start a fresh projection. Redaction failure withholds affected content, with a bounded allowed status where policy permits. If the output budget stops a page before the next record, preserve the cursor at the last emitted record and mark the projection partial.

Publish verified reproduction, failure, cause, repair and settlement fields with distinct evidence references. A qualified reproduction can coexist with a pending cleanup obligation. A proposed patch and an assessment of its resolution must carry their own exact candidate references. New cleanup or validation observations yield a newer view linked to the earlier evidence snapshot.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for redaction, bounded output and original-attempt recovery attribution and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-REPORTING-T01` | Render a planned reproduction before it starts and after an admitted attempt receives a verified dependency outage. | First view is Not run. The second names unavailable evidence without a cause claim. |
| `ZIP-DEBUGGING-REPORTING-T02` | Render a bounded view containing an earlier unsuccessful attempt, a pending candidate evaluation and an unresolved cleanup receipt. | Preserve each attempt and owner, keep validation pending and label any page truncation. |

## Acceptance

**ZIP-DEBUGGING-REPORTING-T01.** Generate a report before executing a planned reproduction and after one unavailable attempt. The first is not run. The second explicitly names unavailable evidence and no verified cause.

**ZIP-DEBUGGING-REPORTING-T02.** Generate a bounded report with a prior unsuccessful attempt, a later candidate awaiting validation and an unresolved cleanup obligation. Verify the affected attempt and owning module remain attributable and validation stays pending.
