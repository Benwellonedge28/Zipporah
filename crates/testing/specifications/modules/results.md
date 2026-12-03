# Observed result model

**ZIP-TESTING-RESULTS-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/results.rs`

## Boundary and inputs

Store an immutable attempt record with candidate digest, stable case ID, attempt ID, runner edition, exact status, normalized report reference and evidence scope. Distinguish Passed, Failed, TimedOut, Skipped, Blocked and Unresolved. Bind parsed results to actual observed runner receipt.

## Behavior and failure handling

Check candidate and attempt ownership before accepting. An exact receipt replay reuses the existing observation. Incompatible values for the same authoritative observation conflict. A later attempt keeps its own identity, and a later snapshot cannot erase evidence of an earlier failure. Unknown external effects remain independent from assertion status.

## Record and acceptance gate

Key the attempt by candidate tree, case ID, case revision, and attempt ID assigned before dispatch. Within the attempt, commit versioned snapshots of runner identity, actual process disposition, report qualification, containment and cleanup evidence, and independently scoped assertion verdict. Unknown dispatch is a pending obligation and cannot be collapsed into an assertion result.

| Observed condition | Case treatment |
| --- | --- |
| Deadline expired after verified start | TimedOut, preserving incomplete observations |
| Mandatory report missing, empty, malformed or stale | Blocked unless a verified terminal failure is already recorded |
| Runner or assertion proves failure | Failed with exact evidence and report/cleanup state |
| Qualified successful execution, matched complete report, passed required assertions and settled cleanup | Passed |
| Explicit skip | Skipped, which cannot satisfy a mandatory case |
| Execution or required cleanup cannot be reconciled | No qualifying pass, retain outstanding obligation |

Keep executed, skipped and blocked records attributable independently from flake classification. Later success does not erase earlier failure. Do not grant a retry while the prior effect is unresolved. A consumer must obtain scoped current evidence rather than relying on report text.

## Immutable observations and current projection

Keep admitted attempt identity and evidence snapshots distinct. A later owning cleanup or report receipt can complete a prior partial assessment while retaining the original persisted snapshot. Append a new snapshot through the expected-revision journal and link it to its predecessor. Bind the snapshot to the exact attempt and evidence set. Duplicate delivery contributes once. Conflicting authoritative observations about the same field and receipt identity remain blocked pending reconciliation.

For a current projection, record verified terminal outcome, report qualification, assertion verdict and settlement as separate fields. Prefer a verified timeout over a generic failure caused solely by that timeout. Preserve a separately verified assertion failure if both are present. An explicit skip needs an attributable skip observation. It never derives from missing output. Pass requires qualified success and settled cleanup. Expose the snapshot identity with the projection so stable and regression consumers can distinguish historical results from qualified current evidence.

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-RESULTS-T01` | Record failed attempt A with pending cleanup, then attach qualified cleanup to A in a new snapshot. Record passing retry B and replay its receipt. | Both A snapshots retain failure, B is counted once and the settled retry remains a separate attempt. |

## Acceptance

**ZIP-TESTING-RESULTS-T01.** Record a failed attempt then a passing authorized retry. Both remain readable with separate identities. Replay the second receipt and ensure it is counted once. Attach qualified cleanup to a partial snapshot of the first attempt and verify the original failure and both immutable snapshots remain readable.
