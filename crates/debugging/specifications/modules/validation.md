# Repair verification

**ZIP-DEBUGGING-VALIDATION-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/validation.rs`

## Boundary and inputs

Pin the exact patch digest, approved reproduction, chosen regressions, baseline and comparable environment. Execute only within the reviewed synthetic application scope. Compare actual original and candidate observations with the owning requirement evidence.

## Behavior and failure handling

Require reproduced baseline and accepted candidate evaluation to claim resolution of the observed failure. A missing baseline restricts the claim. Keep failed attempts, flaky observations and unsupported checks visible. Validation supplies evidence for review and confers no authoritative write or publication permission.

## Acceptance

**ZIP-DEBUGGING-VALIDATION-T01.** Use a candidate that passes only when the baseline was never reproduced. Report a qualification limit, then provide contradictory observed regression evidence and verify no accepted repair.
