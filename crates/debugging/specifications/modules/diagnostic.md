# Qualified diagnosis input

**ZIP-DEBUGGING-DIAGNOSTIC-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/diagnostic.rs`

## Boundary and inputs

Normalize bounded observed error, trace and source-span data against exact candidate and toolchain provenance. Pin decoder edition and distinguish unknown spans, malformed records and incomplete streams. Accept untrusted tool text only as input data.

## Behavior and failure handling

Reduce through an authorized redaction boundary before human, model or audit disclosure. Keep secret values and opaque external errors out of normalized fields. A normalized diagnostic is evidence for classification and may be inconclusive. It conveys no repair or execution authority.

## Acceptance

**ZIP-DEBUGGING-DIAGNOSTIC-T01.** Insert a synthetic canary in raw diagnostic text and remove a qualified span. Verify the canary is absent from normalized evidence and the missing span remains explicit.
