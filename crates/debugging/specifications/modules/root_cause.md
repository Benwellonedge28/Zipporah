# Evidence-bound cause assessment

**ZIP-DEBUGGING-ROOT-CAUSE-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/root_cause.rs`

## Boundary and inputs

Compare bounded candidate explanations using verified signatures, exact inputs, qualified trace and falsifying observations. Preserve rationale, alternative causes and scope of confidence. Distinguish correlation, demonstrated mechanism and insufficient evidence. Use deterministic ordering for equivalent evidence.

## Behavior and failure handling

A proposed or apparently effective patch cannot prove the asserted cause on its own. Qualify a cause only when comparable controlled observations support it and contradicting required evidence is resolved. Keep uncertainty visible and route unresolved claims to the owning reviewer.

## Mechanism qualification

Evaluate one sealed snapshot containing candidate, failure signature, pinned hypothesis revisions, comparable observation references and remaining alternatives. Validate the ownership, qualification and scope of each reference. Use the discriminating rule committed with the [hypothesis](hypothesis.md), recording each alternative as contradicted, out of scope under the pinned plan, or still plausible. Preserve an ordered record of supporting and conflicting observations.

| Evidence state | Assessment |
| --- | --- |
| Incomplete, incomparable or unresolved conflicting mandatory evidence | Insufficient evidence |
| Association observed while the discriminating check is missing or an alternative remains plausible | Correlation |
| Qualified baseline reproduces the signature and a comparable controlled observation demonstrates the predicted mechanism, with required alternatives resolved | Demonstrated mechanism in the recorded scope |

Record evidence references, the mechanism claim and its exact scope, remaining uncertainty and the review owner. A patch outcome enters [validation](validation.md) with independent regression and verification checks. The cause assessor never dispatches runs or writes source. Budget exhaustion preserves a partial assessment as insufficient evidence and routes it through the owning session.

## Alternatives, contradictions and evidence cutoff

Pin the current hypothesis revision set, required discriminating observations and evidence cutoff. A required observation must match the declared comparison and qualified trace interval. Association across incomparable inputs or an unqualified trace interval cannot support a mechanism. A required contradiction stays visible and blocks the mechanism until independently reconciled or resolved by the pinned discriminating rule.

Mark an alternative as contradicted only using its scoped falsifying observation. Record plan-based exclusions with their reviewed rule. An unresolved plausible alternative limits the claim to correlation or insufficient evidence, according to the qualified support present. Preserve the exact input references, reasons and scope in the assessment. A later hypothesis edit, controlled result or repair observation needs a separate scoped assessment.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for the discriminating fixture and assessment scope against qualified observations and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-ROOT-CAUSE-T01` | Offer a qualified candidate pass and two plausible explanations with no discriminating observation. | Record at most scoped association or insufficient evidence. No single mechanism is demonstrated. |
| `ZIP-DEBUGGING-ROOT-CAUSE-T02` | Use a benign configuration fixture and vary one reviewed field to test a pinned parsing prediction. Repeat with an unresolved required alternative. | Support the mechanism only when baseline, discriminating observation and required alternatives qualify. |

## Acceptance

**ZIP-DEBUGGING-ROOT-CAUSE-T01.** Supply a passing candidate repair and two plausible competing hypotheses with no discriminating evidence. Verify no single cause is certified.

**ZIP-DEBUGGING-ROOT-CAUSE-T02.** Use an approved synthetic configuration fixture to demonstrate a predicted parsing failure by varying one factor. Verify a scoped mechanism only when the baseline and discriminating observation qualify and the required alternatives are resolved.
