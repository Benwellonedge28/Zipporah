# Qualified diagnosis input

**ZIP-DEBUGGING-DIAGNOSTIC-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/diagnostic.rs`

## Boundary and inputs

Normalize bounded observed error, trace and source-span data against exact candidate and toolchain provenance. Pin decoder edition and distinguish unknown spans, malformed records and incomplete streams. Accept untrusted tool text only as input data.

## Behavior and failure handling

Reduce through an authorized redaction boundary before human, model or audit disclosure. Keep secret values and opaque external errors out of normalized fields. A normalized diagnostic is evidence for classification and may be inconclusive. It conveys no repair or execution authority.

## Signature and redaction boundary

Bind the observation to candidate tree, attempt, enrolled tool and decoder edition, verified failure class, and qualified source location when available. Derive a versioned FailureSignature from the stable allowed fields declared by the decoder. Keep candidate and attempt bindings in the evidence envelope. Exclude free-form messages, timestamps, host paths, credentials and per-run identifiers from signature inputs. Unknown required components produce an incomplete signature that cannot qualify a claimed reproduction match.

Validate source locations against the pinned candidate and preserve unknown, unmapped and malformed states. Apply the redaction policy to structured fields and fallback text before any normalized report, evidence reference exposed to consumers or model input. If the policy is unavailable, return a typed blocked observation and expose only allowed status metadata. Bounded decoding preserves earlier redacted records and marks incomplete streams. [Reproduction](reproduction.md) consumes the qualified signature and comparison evidence. This module performs no dispatch.

## Canonical signature inputs and disclosure checks

Pin a signature schema per qualified decoder edition. The signature uses typed stable fields in schema order with explicit missing or present states and a versioned canonical representation. Required missing or unmapped fields prevent a qualifying match. Candidate, attempt, authorized scope and origin digest stay in the evidence envelope, where consumers check them separately from signature equality. Cross-edition comparison requires a reviewed compatibility rule that names the exact preserved fields.

Only approved nonsecret stable fields may enter signature construction. Redact free text, provider fields and fallback fragments before publishing projections. If the redaction authority is unavailable or a field cannot be classified, withhold the affected derived observation and expose only allowed status. A retained signature or digest reference conveys neither disclosure permission nor execution authority.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for signature field definitions and redaction fixtures for each decoder edition and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-DIAGNOSTIC-T01` | Feed a valid synthetic diagnostic carrying `SYNTHETIC_CANARY` in free text and no valid source span. | Safe normalized output omits the canary and explicitly records the location as unknown. |
| `ZIP-DEBUGGING-DIAGNOSTIC-T02` | Change only the observation timestamp, omit a required signature component in another record, then make redaction unavailable. | Timestamp preserves signature identity, the missing component blocks a signature match, and unavailable redaction exposes only permitted status. |

## Acceptance

**ZIP-DEBUGGING-DIAGNOSTIC-T01.** Insert a synthetic canary in raw diagnostic text and remove a qualified span. Verify the canary is absent from normalized evidence and the missing span remains explicit.

**ZIP-DEBUGGING-DIAGNOSTIC-T02.** Vary only a run timestamp and verify the resolved failure signature stays stable. Remove a required signature field and verify the result is incomplete. Disable the redaction policy and verify only allowed blocked status metadata appears.
