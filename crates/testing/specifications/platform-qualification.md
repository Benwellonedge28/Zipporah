# Test runner platform qualification

**ZIP-TESTING-PLATFORM-001 · v1.0 · Owner:** Testing maintainers. **Maturity:** D4 candidate. Proposed qualification plan.

Qualify exact combinations of host profile, target, runner and parser editions, fixture representation, installed controls and accepted result shapes. The [platform standard](../../../PORTABILITY_STANDARD.md) requires actual supported-platform observations. The [conformance plan](cross-module-conformance.md) defines shared fixture sequences.

## Evidence record and gates

Use one sealed synthetic candidate and declared suite for each reviewed combination. Record actual runner identity, policy edition, installed profile, concrete fixture revision, report parser version and observed process, parser and teardown receipts. An accepted report is always scoped to the actual attempt and pinned case revisions. A supported runner can still return a failed or blocked case.

| Qualification dimension | Required observations |
| --- | --- |
| Fixture representation | Scoped destination semantics match the target filesystem, including case, alias collisions and approved path boundaries. Interrupted staging releases no fixture receipt. |
| Containment | Installed roots, environment, resource limits and declared network controls match the required profile. Missing mandatory proof blocks launch. |
| Runner outcomes | Explicit skip, verified timeout, calculation failure and assertion failure remain distinguishable. A qualified timeout may coexist with pending teardown. |
| Parser and report identity | Complete valid report qualifies only for the exact attempt. Empty, malformed, truncated, foreign and stale reports cannot meet a mandatory report requirement. |
| Retry and teardown | Count launches at the owning boundary. A lost reply recovers the same attempt. A retry starts only after original settlement, fresh admission and an available slot. |

## Review handoff

Use [FIXTURES-T02](modules/fixtures.md), [ISOLATION-T02](modules/isolation.md), [EXECUTION-T02](modules/execution.md) and [FLAKY-DETECTION-T02](modules/flaky_detection.md) as anchors. Also exercise malformed report versus missing report and an explicit skip versus timeout under the same qualified parser edition. Compare binary, toolchain and environment for any claimed equivalence across profiles. Keep a local simulated fixture and a native supported-platform observation distinct.

Return Supported only for a binding with each required probe qualified. Record Unsupported for known missing capability and Unavailable for absent evidence, and require revalidation after scope or policy changes. Coverage and performance instrumenters require their own binding and evidence. This design does not assign support to any specific runner or platform.
