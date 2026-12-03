# Repair verification

**ZIP-DEBUGGING-VALIDATION-001 · v1.2 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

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
| Verified reproduction | Signature persists or a mandatory regression fails | Failed |
| Unavailable, not reproduced or incompatible | Candidate passes | Limited evidence, no verified resolution |
| Any baseline | Required candidate evidence unavailable or incompatible | Blocked, retaining known failures independently |

Preserve earlier attempts and inconsistent observations. A retry under changed inputs creates separate evidence. Revalidate the patch and exact resulting tree before reuse. Neither this verdict nor a generated hypothesis can authorize application, publication or broader target access.

## Acceptance

**ZIP-DEBUGGING-VALIDATION-T01.** Use a candidate that passes only when the baseline was never reproduced. Report a qualification limit, then provide contradictory observed regression evidence and verify no accepted repair.
