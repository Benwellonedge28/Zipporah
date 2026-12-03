# Controlled reproduction

**ZIP-DEBUGGING-REPRODUCTION-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/reproduction.rs`

## Boundary and inputs

Recreate an approved isolated ordinary application failure with pinned candidate, synthetic input, runner and environment. Compare normalized failure signature to the observed baseline and vary one declared relevant factor when required. Resolve debugging.max_attempts and debugging.deadline_ms before each attempt.

## Behavior and failure handling

Charge an attempt through its owning enrollment. Reject a new attempt when the charged count reaches the effective cap or trusted monotonic time reaches the effective deadline. Preserve actual failure, no-reproduction, timeout and unavailable dependencies independently. A changed environment or inconclusive result leaves uncertainty explicit. Keep an external effect unresolved until its original owner settles it.

## Comparison and resource admission

Pin exact approved ordinary application fixture, baseline tree, trusted runner and toolchain edition, redacted environment identity, inputs, expected failure signature and signature-normalizer edition. A comparison must identify any deliberately varied dimension. A failure receipt from a different baseline or incompatible environment remains an observation only.

Resolve the tighter approved attempt cap and deadline, with the deadline expressed using the composed live monotonic clock. Check equality as exhausted. Record the slot charge and intent through [session](session.md) before dispatch, then recheck authority and deadline at the launch gate. Issue zero new launches when either bound is reached. Cancellation signals the owning supervisor and never clears uncertain settlement.

Return Reproduced only for a trusted matching failure under the declared comparison. A completed comparable run without that failure is NotReproduced. Missing dependencies, incomplete evidence or incompatible inputs are Inconclusive. A transport timeout is an independent execution observation and cannot stand in for a verified failure signature.

## Source comparison and settled attempt handoff

Use the exact session attempt and [qualified diagnosis](diagnostic.md) when submitting comparison evidence. Classify a completed comparable observation with a different or absent signature as NotReproduced. A missing signature field, failed collection, timeout before the comparison completes or unavailable dependency yields Inconclusive. Record the terminal outcome independently from the reproduction classification. A qualifying observed match can be retained while cleanup is pending, with that obligation visible and no later dispatch admitted before settlement.

Recheck effective cap and deadline at both the journal claim and supervisor launch. The session owner makes a charged intent replay idempotent. If authority or time expires after the claim and before dispatch, fence the attempt through that owner and record whether dispatch occurred. An uncertain observation never releases a charge or grants another attempt.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-REPRODUCTION-T01` | Use one approved local parsing fixture with a baseline signature. Return a matching observation, a complete comparable absence, and a dependency outage in separate runs. Exhaust the resolved attempt bound. | Observe Reproduced, NotReproduced and Inconclusive respectively. The exhausted session admits zero additional launches. |

## Acceptance

**ZIP-DEBUGGING-REPRODUCTION-T01.** Run a previously observed benign failure under equivalent inputs and then a nonreproducing or unavailable runner. Verify the latter retains uncertainty. Exhaust the bound and confirm zero additional launches.
