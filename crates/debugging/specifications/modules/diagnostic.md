# Qualified diagnosis input

**ZIP-DEBUGGING-DIAGNOSTIC-001 · v1.2 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/diagnostic.rs`

## Boundary and inputs

Normalize bounded observed error, trace and source-span data against exact candidate and toolchain provenance. Pin decoder edition and distinguish unknown spans, malformed records and incomplete streams. Accept untrusted tool text only as input data.

## Behavior and failure handling

Reduce through an authorized redaction boundary before human, model or audit disclosure. Keep secret values and opaque external errors out of normalized fields. A normalized diagnostic is evidence for classification and may be inconclusive. It conveys no repair or execution authority.

## Signature and redaction boundary

Bind the observation to candidate tree, attempt, enrolled tool and decoder edition, verified failure class, and qualified source location when available. Derive a versioned FailureSignature from the stable allowed fields declared by the decoder. Keep candidate and attempt bindings in the evidence envelope. Exclude free-form messages, timestamps, host paths, credentials and per-run identifiers from signature inputs. Unknown required components produce an incomplete signature that cannot qualify a claimed reproduction match.

Validate source locations against the pinned candidate and preserve unknown, unmapped and malformed states. Apply the redaction policy to structured fields and fallback text before any normalized report, evidence reference exposed to consumers or model input. If the policy is unavailable, return a typed blocked observation and expose only allowed status metadata. Bounded decoding preserves earlier redacted records and marks incomplete streams. [Reproduction](reproduction.md) consumes the qualified signature and comparison evidence. This module performs no dispatch.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for signature field definitions and redaction fixtures for each decoder edition and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-DEBUGGING-DIAGNOSTIC-T01.** Insert a synthetic canary in raw diagnostic text and remove a qualified span. Verify the canary is absent from normalized evidence and the missing span remains explicit.

**ZIP-DEBUGGING-DIAGNOSTIC-T02.** Vary only a run timestamp and verify the resolved failure signature stays stable. Remove a required signature field and verify the result is incomplete. Disable the redaction policy and verify only allowed blocked status metadata appears.
