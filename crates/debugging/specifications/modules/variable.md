# Redacted scoped inspection

**ZIP-DEBUGGING-VARIABLE-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/variable.rs`

## Boundary and inputs

Read typed bounded values only from the enrolled owned process scope and approved source class. Bind value identity to session, scope, frame, event and exact binary. Prefer observation methods that do not execute application code. Missing type, authorization or disclosure evidence yields withheld or unavailable.

## Behavior and failure handling

Apply redaction before serialization or modeling and avoid side-effectful evaluation. Bound depth, bytes and item count independently. Distinguish a genuine empty value from omitted data. A reference to a variable cannot reopen memory or widen process scope.

## Read-only snapshot and value states

Require the exact owned application session, stopped-event revision, frame identity, approved data class and current read scope before obtaining a value. Use the enrolled typed snapshot interface with read-only field selection. Reject evaluation, implicit calls and continuation after the snapshot changes. A front end receives an opaque observation reference that binds the original event and confers no read authority.

Project authorized fields under resolved depth, item and byte budgets. Apply redaction before exposing either values or storage references. Distinguish Observed, Withheld, Unavailable and Truncated, including explicit empty containers when observed. If an event resumes or access is revoked during the observation, discard unpublished values and return the applicable typed state. [Stack trace](stack_trace.md) supplies the frame binding.

## Observation budgets and publication fence

Charge the read against resolved depth, item and byte budgets before requesting typed snapshot fields. Treat a verified empty value, an omitted subtree and an unavailable value as distinct observations. Apply the approved data classification to each emitted field. Aggregate truncation can report authorized counts when the policy permits them, without inferring unread values.

Bind every live view and continuation to the exact stopped-event revision and authorized frame. Recheck that binding and disclosure authority before publication. Resume or revocation fences unpublished live values and leaves a typed stale or withheld result. A previously redacted historical view remains subject to fresh disclosure authority. It provides no continuation into a new stopped snapshot.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for snapshot fencing, read-only adapter conformance and redaction before serialization and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-VARIABLE-T01` | Offer a permitted empty value, a field containing a synthetic sensitive value, and a frame outside the current granted scope. | Show the permitted empty value and withhold the other two. No sensitive value appears in serialized output. |
| `ZIP-DEBUGGING-VARIABLE-T02` | Advance the owned fixture from stop S1 to S2 before publishing the S1 value. In S2 compare an observed empty container with a budget-omitted subtree. | Deny the stale observation and preserve empty and omitted as distinct states. |

## Acceptance

**ZIP-DEBUGGING-VARIABLE-T01.** Provide a synthetic sensitive value and an inaccessible frame. Confirm both remain withheld in output and a permitted ordinary value is shown only within the authorized scope.

**ZIP-DEBUGGING-VARIABLE-T02.** Resume the benign synthetic fixture after selecting a frame and request the old observation. Verify stale scope. In a fresh snapshot verify an empty container remains distinct from omitted descendants.
