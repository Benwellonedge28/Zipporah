# Debugger capability negotiation

**ZIP-DEBUGGING-ADAPTERS-MOD-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/mod.rs`

## Boundary and inputs

Select the approved DAP, GDB or LLDB adapter by exact identity, edition, target and policy-supported features. Separate read-only analysis from owned process launch or explicitly authorized attachment. Discovery records metadata only and does not acquire ownership.

## Behavior and failure handling

Reject missing required qualification or ambiguous selection before setup. No fallback to another debugger or process. Bind successful selection to the current scope, attempt and allowed operations. Unsupported input leaves the session inactive and explicit.

## Capability proof and setup

Resolve adapter identity, edition, verified platform and exact supported operation set against the current session plan. Record the candidate binary and owned target identity alongside the selected capability evidence. Discovery emits qualified metadata without starting a debugger.

Before setup recheck authority, requested capabilities and the selected binding. Return unsupported or ambiguous without implicit substitution. [Session](../session.md) owns permission, attempt budget and cleanup for any effectful setup.

## Admission result and proof expiry

Pin the enrolled adapter identity, qualified binary and target profile, owned session and observation kind. The selection record describes allowed typed operations and evidence edition. A capability recorded for a different adapter generation, scope or target remains historical evidence. Selection can return qualified, ambiguous, unsupported or unavailable proof before any setup.

At the owning session boundary, recheck the current selection against the requested operation, live authority and attempt budget. A separately allowed read-only historical projection cannot confer live target control. A stale or revoked binding blocks new setup. Existing obligations remain owned by [session](../session.md) and its assigned supervisor.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for selection, generation and ownership fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-ADAPTERS-MOD-T01` | Offer an unenrolled adapter alongside a running but unrelated synthetic process. | Report unavailable and record zero launches or attachments. |
| `ZIP-DEBUGGING-ADAPTERS-MOD-T02` | Offer two qualified adapters without a selection. Explicitly select one, then change the target binding. | Reject ambiguity before setup. The selected adapter needs a fresh target proof after the change. |

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-MOD-T01.** Provide an unqualified adapter and a running unrelated synthetic target. Verify the session reports unavailable and makes no process or attach calls.

**ZIP-DEBUGGING-ADAPTERS-MOD-T02.** Enroll two compatible adapters without a reviewed selection and verify zero setup operations. Explicitly select one and require fresh proof when its target changes.
