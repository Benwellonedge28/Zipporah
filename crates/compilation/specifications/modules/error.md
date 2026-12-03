# Build failure taxonomy

**ZIP-COMPILATION-ERROR-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/error.rs`

## Boundary and inputs

Represent missing toolchain, unsupported target, denied policy, failed exit, timeout, output exhaustion, incomplete artifact and ambiguous outcome as distinct typed observations. Include only scoped safe references. Do not normalize different terminal states into a generic success or retry.

## Behavior and failure handling

A definite prelaunch failure emits no accepted build. An ambiguous dispatch or promotion requires original-intent reconciliation. An observed failure may retain verified diagnostic evidence but cannot qualify cache reuse. Redact adapter errors and preserve cleanup obligations independently from build outcome.

## Acceptance

**ZIP-COMPILATION-ERROR-T01.** Inject a nonzero compiler exit, timed-out build and missing required artifact under zero exit. Verify distinct statuses and no accepted cache result for any.
