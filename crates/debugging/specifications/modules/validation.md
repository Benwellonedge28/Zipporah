# Repair verification

**ZIP-DEBUGGING-VALIDATION-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/validation.rs`

## Boundary and inputs

Pin the exact patch digest, approved reproduction, chosen regressions, baseline and comparable environment. Execute only within the reviewed synthetic application scope. Compare actual original and candidate observations with the owning requirement evidence.

## Behavior and failure handling

Require reproduced baseline and accepted candidate evaluation to claim resolution of the observed failure. A missing baseline restricts the claim. Keep failed attempts, flaky observations and unsupported checks visible. Validation supplies evidence for review and confers no authoritative write or publication permission.

## Evidence matrix

Bind the verdict to original tree, exact proposed patch digest and resulting candidate tree, fixture version, reviewed environment equivalence policy, reproduction signature and required regression case revisions. Consume authorized verification evidence for each exact binding. The debug validator projects a verdict and acquires no write authority.

| Baseline | Candidate and regression evidence | Result |
| --- | --- | --- |
| Verified reproduction | Qualified target check clears the signature and all mandatory regressions qualify | Resolution supported for the exact candidate |
| Any baseline | Qualified candidate failure or failed mandatory regression | Failed |
| Unavailable, not reproduced or incompatible | Candidate passes | Limited evidence, no verified resolution |
| Any baseline | Required candidate evidence unavailable or incompatible, with no verified mandatory failure | Blocked |

Preserve earlier attempts and inconsistent observations. A retry under changed inputs creates separate evidence. Revalidate the patch and exact resulting tree before reuse. Neither this verdict nor a generated hypothesis can authorize application, publication or broader target access.

## Evidence reduction and conflicting observations

Seal the baseline and candidate comparison plan with exact tree and patch bindings, fixture identity, required case IDs and policy edition. Validate attempt provenance and comparable environment before considering a pass or failure. A verified current candidate failure or failed mandatory regression produces Failed regardless of baseline availability. Keep missing baseline and other unavailable evidence visible alongside it. Conflicting receipts for a required observation block that observation pending owner reconciliation.

With no verified failure, missing required candidate evidence blocks qualification. If required candidate and regression evidence qualifies but the baseline was never reproduced under the pinned comparison, record Limited evidence. Support resolution only when the same pinned failure was reproduced on the baseline and the qualified current candidate clears it, with all required regressions accepted. Record the evidence snapshot and verdict together so a candidate edit or a changed policy cannot inherit the prior verdict.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-VALIDATION-T01` | Supply qualified candidate success with no reproduced baseline, then attach independently qualified failure for a mandatory regression. | Record Limited evidence first and Failed after the required regression failure. Neither snapshot qualifies a repair. |

## Acceptance

**ZIP-DEBUGGING-VALIDATION-T01.** Use a candidate that passes only when the baseline was never reproduced. Report a qualification limit, then provide contradictory observed regression evidence and verify no accepted repair.
