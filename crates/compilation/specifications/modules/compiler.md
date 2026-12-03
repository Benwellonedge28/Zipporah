# Supervised compiler dispatch

**ZIP-COMPILATION-COMPILER-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/compiler.rs`

## Boundary and inputs

Accept a validated BuildPlan and evidence for the exact enrolled compiler, live authorization and resolved resource envelope. Verify the required target, stage inputs and structured arguments. Compose Terminal and Resources through their approved ports and retain current ownership in the attempt.

## Behavior and failure handling

Capture actual stage receipt, diagnostics, artifact evidence and group cleanup independently. Compiler exit zero is insufficient without required outputs. An unsupported compiler or missing mandatory control denies before dispatch. Unknown effects keep the original attempt for reconciliation.

## Dispatch handoff

Match the plan's stage, candidate, snapshot, toolchain and target to the prepared inputs before reserving a dispatch. [Build](build.md) owns intent and stage ordering. The launch request binds the intent ID, exact enrolled executable, ordered argument vector, admitted working root and [environment](environment.md) reference. Terminal verifies these bindings and current authority at launch and owns the process receipt. An adapter or executable alias cannot override them.

Before launch, return a typed blocked result for missing executable evidence, changed inputs, revocation or unsupported containment. After possible launch, only the original intent can be reconciled. On cancellation request Terminal stop and retain pending cleanup until notified by the owner. Transfer the exit receipt, [diagnostic](diagnostics.md) status and verified [artifact](artifacts.md) references independently to build qualification. Replay returns the authoritative observation under the original intent.

## Final admission and outcome attribution

Submit one structured stage request bound to the immutable plan, stage intent, enrolled executable, selected toolchain and target proof, environment, working root and admitted resource envelope. Terminal supplies the final proof for the executable and the installed controls at launch. A resolution from preparation can be used only while its selected identities still match the effect. A rejected or expired proof is a prelaunch block when Terminal confirms no dispatch. If effect is uncertain, leave the stage unresolved.

Keep admission, dispatch, exit, diagnostic decoding, output qualification and cleanup as separate observations. An adapter can describe an output and return diagnostic records. Only the owning process receipt can establish exit, and artifact verification establishes output qualification. Forward scoped results through the original stage intent. The dispatcher may reuse an exact receipt without another resource charge or launch.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for adapter launch checks and Terminal stop and reconciliation receipts and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-COMPILER-T01` | Offer a different executable with the enrolled compiler's display name. For a separately approved fixture, suppress the launch acknowledgement. | Deny the first with zero launches. Preserve the original intent for the second and withhold terminal success until it is verified. |
| `ZIP-COMPILATION-COMPILER-T02` | Replace the executable after preparation. Separately cancel a verified running mock stage with group settlement still pending. | Deny the stale binding with zero launches. Hold the second stage's outstanding obligation until Terminal confirms cleanup. |

## Acceptance

**ZIP-COMPILATION-COMPILER-T01.** Choose an unapproved compiler with the same displayed name and verify zero dispatch. Lose the output acknowledgement for an approved fixture and verify no terminal success without current evidence.

**ZIP-COMPILATION-COMPILER-T02.** Change the enrolled executable between preparation and the launch recheck, then cancel a separate dispatched fixture. Verify zero launches for the first intent and pending settlement for the second until Terminal confirms cleanup.
