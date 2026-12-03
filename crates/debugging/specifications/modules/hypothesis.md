# Typed hypothesis record

**ZIP-DEBUGGING-HYPOTHESIS-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/hypothesis.rs`

## Boundary and inputs

Record a bounded proposed explanation tied to exact failure signature, reviewed candidate and supporting observations. Include a measurable predicted outcome, explicit discriminating or falsifying check and unresolved assumptions. Keep proposed, supported, contradicted and untested statuses distinct.

## Behavior and failure handling

A hypothesis changes status only after relevant qualified evidence under comparable inputs. Preserve competing explanations and earlier observations. An authorized synthetic check may test the claim but cannot introduce unrelated effects or automatically patch a repository.

## Pinned prediction and evidence transitions

A hypothesis revision pins candidate, failure signature, proposed mechanism, bounded scope, assumptions, evidence references, expected observation, alternative outcome and falsification rule. A named factor in the approved local synthetic fixture is the only intended change for each comparison. The session owns revision-checked evidence attachment. An edited prediction creates a new revision and preserves the prior evidence and decision.

| Scoped observation | Assessment |
| --- | --- |
| Proposed explanation without a qualified observation | Untested |
| Qualified observation meets the pinned prediction and discriminating rule | Supported within the tested scope |
| Qualified observation meets the pinned falsification rule | Contradicted within the tested scope |
| Incomplete, unavailable or incomparable observation | Preserve prior assessment and attach the inconclusive evidence |
| Current qualified observations support and contradict the same revision | Record the conflict and block cause qualification pending review |

Retain alternatives and prior observations in deterministic order by hypothesis identity and evidence reference. The [reproduction](reproduction.md) and [session](session.md) owners handle any authorized execution, settlement and budget accounting. Hypothesis assessment consumes a bounded evidence snapshot and is read-only.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for evidence conflict handling and revision-checked session updates and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-HYPOTHESIS-T01` | Pin a prediction about the count of tokens for an approved synthetic parser input. Attach a qualified observation that falsifies it and leave a second prediction unexecuted. | The first is Contradicted and preserves its evidence. The second remains Untested. |
| `ZIP-DEBUGGING-HYPOTHESIS-T02` | Attach qualified supporting and contradicting observations for the same prediction revision, then make a further runner unavailable. | Keep both observations and block cause qualification. The unavailable runner adds no new support or contradiction. |

## Acceptance

**ZIP-DEBUGGING-HYPOTHESIS-T01.** Observe a result contradicting the predicted behavior. Record it as contradicted without replacing the attached evidence. Leave a separate unexecuted check marked untested.

**ZIP-DEBUGGING-HYPOTHESIS-T02.** Attach a matching prediction and a qualified contradictory observation to the same revision. Verify both remain visible and cause qualification is blocked. Repeat with an unavailable runner and verify the prior assessment remains unchanged.
