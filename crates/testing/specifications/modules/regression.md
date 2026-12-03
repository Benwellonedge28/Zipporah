# Comparable regression tests

**ZIP-TESTING-REGRESSION-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/regression.rs`

## Boundary and inputs

Pin baseline and candidate inputs, equivalent runner/toolchain, exact fixtures and comparison conditions. Normalize expected status and observed evidence without changing the recorded originals. Distinguish scope changes, new failure, resolved failure and absent baseline.

## Behavior and failure handling

A fixed verdict requires an observed baseline failure and accepted candidate evidence under a qualified comparison. Preserve failed and partial attempts. Environmental differences or unsupported adapters prevent unqualified claims. Require current mandatory regressions separately from the targeted test.

## Comparison identity and verdict

Pair a baseline and candidate by stable case ID and an exact semantic fixture and case binding. Pin the runner and parser editions, toolchain, target, seed, environment and isolation. A reviewed compatibility rule may permit an explicitly named difference and must be pinned before comparison. Candidate and baseline tree identities remain distinct. The allowed change and acceptance policy are part of the comparison record.

| Qualified baseline | Qualified candidate | Verdict |
| --- | --- | --- |
| Pass | Fail | Regression |
| Fail | Pass | Resolved failure |
| Fail | Fail | Failure persists, with signatures recorded separately |
| Pass | Pass | Consistent pass |

An absent baseline, unqualified outcome or incompatible pair yields a typed unavailable comparison with its reason. Skip, timeout and malformed results remain individually traceable and do not supply pass or assertion-failure evidence to this table. Store both original result references and the rule digest. Replays produce the same comparison without overwriting either record. A resolved failure in one case leaves unrelated mandatory regressions to their own gates.

## Compatibility decisions and observation selection

Pin both result snapshot references and the exact compatibility rule before producing a comparison. Verify each result's candidate, case revision, attempt identity and settled disposition against [Results](results.md). Compare every declared environment and case field. An approved rule names the specific permitted difference, its preconditions and scope. It cannot qualify an unrelated change or replace a missing candidate or baseline result.

An otherwise matching case ID with an incompatible definition receives a typed incomparable reason. A result with a failed mandatory assertion can participate only if its observation qualifies under the same comparison bindings. Keep infrastructure failure, timeout, skip and unavailable report separate. If a later result snapshot changes the basis for comparison, generate a separate verdict with both new input references and retain the earlier comparison.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for runner compatibility rules and comparable baseline fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-REGRESSION-T01` | Compare a baseline and candidate with opposite pass indicators and different toolchains, without a compatibility rule. | Report incomparable evidence without a regression verdict. |
| `ZIP-TESTING-REGRESSION-T02` | Under identical approved bindings, test fail-to-pass, pass-to-fail and pass-to-timeout results. | Return Resolved failure, Regression and unavailable respectively. |

## Acceptance

**ZIP-TESTING-REGRESSION-T01.** Change the toolchain between baseline and candidate with no compatibility rule. Verify the comparison reports unavailable, even with different pass indicators.

**ZIP-TESTING-REGRESSION-T02.** Compare qualified fail-to-pass and pass-to-fail observations under identical fixture bindings. Verify Resolved failure and Regression respectively. Substitute a timeout and verify the comparison becomes unavailable.
