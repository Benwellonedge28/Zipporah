# Testing cross-module conformance

**ZIP-TESTING-CONFORMANCE-001 · v1.0 · Owner:** Testing maintainers. **Maturity:** D4 candidate. Planned fixtures.

These scenarios exercise the boundaries from discovery through evidence reporting using existing [mapped acceptance IDs](../../../contracts/requirements/modules/testing.json). See [implementation interfaces](implementation-interfaces.md) for ownership and handoff types.

## Harness and recorded evidence

Seal one candidate, suite graph, fixture revision, seed, parser edition and execution policy per view. Use an isolated synthetic stage, a qualified mock Terminal, explicit process and teardown receipts, and an independently controlled report store. Count actual launches at Terminal and retain all attempt snapshots and report qualification results. Resource exhaustion and deadline fixtures use admitted bounds. Use a native supported runner only after its isolation and parser evidence is qualified.

| Existing acceptance cases | Sequence | Required observations |
| --- | --- | --- |
| [ZIP-TESTING-DISCOVERY-T02](modules/discovery.md) and [ZIP-TESTING-TEST-SUITE-T02](modules/test_suite.md) | Change candidate before resuming discovery. In fresh views present duplicate conflicting definitions and then a cyclic suite graph. | Stale cursor cannot advance, conflicted discovery cannot close, and cyclic graph produces zero plans. |
| [ZIP-TESTING-FIXTURES-T02](modules/fixtures.md) and [ZIP-TESTING-ISOLATION-T02](modules/isolation.md) | Stage case-insensitive path aliases. Then offer a valid fixture plus a proof from another attempt root. | Alias collision blocks publication. Foreign installed proof yields zero launches and keeps original root ownership. |
| [ZIP-TESTING-EXECUTION-T02](modules/execution.md) and [ZIP-TESTING-RESULTS-T01](modules/results.md) | Drop a launch reply, replay intent, reconcile a successful exit with an empty mandatory report. Attach later cleanup evidence. | Exactly one launch, no qualifying pass, and separate immutable snapshots with the same original attempt. |
| [ZIP-TESTING-FLAKY-DETECTION-T02](modules/flaky_detection.md) and [ZIP-TESTING-REPORTING-T01](modules/reporting.md) | Observe failure then pass, replay the passing receipt, and change the report view after the first page. | Both attempts remain, stability is evaluated separately and the cursor cannot combine views. |
| [ZIP-TESTING-REGRESSION-T02](modules/regression.md) and [ZIP-TESTING-COVERAGE-T02](modules/coverage.md) | Compare qualified failure to qualified pass under matching inputs. Supply a missing coverage shard and then an exact ratio below the threshold that rounds up in display. | Scoped resolution requires qualified outcomes. Partial coverage never qualifies, and rounding cannot change the threshold verdict. |

Record actual report decoding, assertion, scope and teardown observations separately. A skipped mandatory case, a timed-out run and an invalid report have distinct evidence. Retain unresolved effects under their owner before allowing another attempt. Native fixture execution and independent design review are pending.
