# Controlled reproduction

**ZIP-DEBUGGING-REPRODUCTION-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/reproduction.rs`

## Boundary and inputs

Recreate an approved isolated ordinary application failure with pinned candidate, synthetic input, runner and environment. Compare normalized failure signature to the observed baseline and vary one declared relevant factor when required. Resolve debugging.max_attempts and debugging.deadline_ms before each attempt.

## Behavior and failure handling

Charge an attempt through its owning enrollment. Reject a new attempt when the charged count reaches the effective cap or trusted monotonic time reaches the effective deadline. Preserve actual failure, no-reproduction, timeout and unavailable dependencies independently. A changed environment or inconclusive result leaves uncertainty explicit. Keep an external effect unresolved until its original owner settles it.

## Acceptance

**ZIP-DEBUGGING-REPRODUCTION-T01.** Run a previously observed benign failure under equivalent inputs and then a nonreproducing or unavailable runner. Verify the latter retains uncertainty. Exhaust the bound and confirm zero additional launches.
