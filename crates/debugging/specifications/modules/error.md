# Debug failure vocabulary

**ZIP-DEBUGGING-ERROR-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/error.rs`

## Boundary and inputs

Expose distinct nonreproducible, invalid target, adapter unavailable, denied attachment, exhausted budget, timeout and incomplete evidence classes. Preserve exact scope and bounded safe evidence. Raw debugger messages must not be presented as trusted control or repair results.

## Behavior and failure handling

Treat unknown launch, attachment or callback outcomes as unsettled until qualified reconciliation. A known prelaunch failure may retry only under current policy and budget. Distinguish unavailable observation from contradicted hypothesis. No error path can produce verified repair or widen debug authority.

## Classification by owning stage

Represent preparation errors, runtime disposition, evidence qualification and assessed reproduction outcome independently. Distinguish NotReproduced after a qualified comparable observation from Inconclusive after adapter loss or unavailable dependencies. [Session](session.md) retains an outstanding obligation for each possible launch or unfinished capture. Only verified reconciliation settles it. Expose a bounded safe reason and evidence reference without embedding adapter text.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for typed classification, redaction and relevant recovery receipts and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-ERROR-T01` | Suppress a valid synthetic completion receipt, then compare a complete comparable no-match result and a missing adapter on separate attempts. | Record unresolved, NotReproduced and Inconclusive respectively. None supplies verified repair. |
| `ZIP-DEBUGGING-ERROR-T02` | Cancel with one outstanding capture receipt. Separately return a verified unavailable dependency before a comparable observation exists. | Keep the first reconciliation obligation open and classify the second as inconclusive. |

## Acceptance

**ZIP-DEBUGGING-ERROR-T01.** Lose one valid result and observe unresolved status. Compare a completed nonreproducing run and a missing adapter. Verify each retains distinct classification and no verified repair.

**ZIP-DEBUGGING-ERROR-T02.** Cancel an attempt while a capture receipt is outstanding, then supply a verified unavailable dependency on a separate attempt. Verify pending reconciliation and inconclusive reproduction remain distinct.
