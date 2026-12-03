# Immutable build execution

**ZIP-COMPILATION-BUILD-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/build.rs`

## Boundary and inputs

Prepare BuildPlan from normalized pinned source, target, adapter and toolchain, required artifact set, structured stages, resolved dependency and environment digests, ownership and finite budgets. Identify the invocation before staging. Run only under the approved supervision and root scope.

## Behavior and failure handling

Persist the stage intent before dispatch. Execute stages in declared order, and stop when any mandatory prerequisite fails or is unknown. Keep diagnostics separate from exit and cleanup. Seal a cacheable result only after successful mandatory stages, verified artifacts and required settlement. Preserve prior observations after interrupted promotion.

## Attempt record and ownership

Persist a versioned attempt record under the composed journal, keyed by the owning operation and attempt IDs. Its immutable bindings are plan digest, workspace, candidate tree, toolchain and adapter editions, ordered stage IDs, and the approved artifact rule set. Each stage records its exact request digest, durable intent, verified Terminal receipt references, and current disposition. The journal owns the revision and serializes commit through expected revision. Terminal owns process-tree and usage observations. Cache owns promotion.

| From | Event | To |
| --- | --- | --- |
| Planned | Current grant and admitted resources, intent committed | Ready to dispatch |
| Ready to dispatch | Owning dispatch accepted under original intent | Dispatched |
| Ready to dispatch or Dispatched | Outcome or acknowledgement cannot be proved | Unresolved |
| Dispatched or Unresolved | Verified stage completion and required settlement | Stage complete or Failed |
| Dispatched or Unresolved | Verified failure with settlement outstanding | Failed with open cleanup obligation |
| Failed with open cleanup obligation | Qualified settlement of the original stage | Failed |
| Stage complete | Further mandatory stage, with fresh checks | Planned for next stage |
| Stage complete | Final mandatory stage and verified manifest | Build qualified |

A previously accepted receipt replays without another dispatch. Cancellation before dispatch fences intent. Cancellation after possible dispatch requests supervised stop and leaves the prior effect unresolved until the owner reconciles it. No worker lock spans native I/O. A qualified build may still fail cache promotion, and a cache receipt cannot replace the build receipt. On restart use the original attempt identity and current evidence, never a saved monotonic deadline.

## Evidence handoff

Pass exact stage evidence and candidate binding to [artifact qualification](artifacts.md). Pass the verified manifest and qualified build receipt to [cache](cache.md). For the acceptance case below, use two ordered synthetic stages. When the first fails, the second has zero dispatches and qualification is absent even with prior staged bytes.

## Dispatch recovery and receipt identity

Use the stage intent identity for the entire dispatch and reconciliation cycle. Bind it to the owning operation, build attempt, stage index and exact launch request digest. A journal claim fences stale workers before Terminal accepts any new dispatch. Attempt and stage bindings are immutable once intent commits. Identical replay returns the stored result; a different request under the same identity is a conflict.

| Authoritative recovery observation | Required action |
| --- | --- |
| Exact matching Terminal receipt | Record it against the original intent and continue only after required settlement |
| Definitive absence of dispatch | Proceed under the original intent only if the fence, current permission, deadlines and admission still permit it |
| Missing, ambiguous or conflicting disposition | Preserve the outstanding obligation and block dependent launch and artifact promotion |

When Terminal proves a mandatory failure before cleanup settles, record that failure immediately and retain cleanup separately. Reconcile in declared stage order from the highest contiguous verified checkpoint. If final qualification is pending and all stages already ran, recover the manifest and verification handoff without redispatching the compiler. See the [recovery](../../../../RECOVERY_STANDARD.md) and [cancellation](../../../../CANCELLATION_STANDARD.md) standards.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-BUILD-T01` | Seed the owned root with the planned output, fail mandatory stage 1 and count dispatches for stage 2. Separately complete both stages and suppress the cache publication reply. | The failed run has zero stage 2 launches. The successful run resolves the original publication intent with one build execution. |

## Acceptance

**ZIP-COMPILATION-BUILD-T01.** Fail a mandatory compile stage while an expected artifact exists in stage. Verify no accepted result. Lose a publication reply after a complete build and resolve the original intent without a duplicate execution.
