# Supervised execution and results

**ZIP-TESTING-EXECUTION-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/execution.rs`

## Boundary and inputs

Accept an authorized pinned TestPlan naming fixture, candidate, runner, epoch, expected reports, isolation and resolved resources. Confirm inputs and containment before launch, record intent first, and use Terminal supervision for execution. Collect bounded raw redacted observations and a normalized report.

## Behavior and failure handling

Bind each result to actual runner receipt and test identity. Report timeout, cancellation, partial report, assertion failure and unknown effect distinctly. Do not retry until all required cleanup and foreign effects settle. A successful status cannot replace a missing mandatory report.

## Intent, supervision and settlement

Pin case revisions, seed, runner and parser editions, required reports, authority epoch and resolved resource and deadline policy in the TestPlan. The execution journal owns attempt identity and intent. Terminal owns dispatch, process-tree and settlement receipts. [Results](results.md) owns recorded case outcomes.

| State | Event or evidence | Next state |
| --- | --- | --- |
| Planned | Authority and isolation rechecked, resources admitted, intent persisted | Dispatch pending |
| Dispatch pending | Terminal acknowledges the original intent | Running |
| Dispatch pending | Terminal verifies terminal disposition for original intent | Collecting |
| Dispatch pending | Authoritative proof of no dispatch and fence committed | Settled without execution |
| Running | Verified exit, stop or timeout | Collecting |
| Dispatch pending or Running | Loss of contact after possible dispatch | Same state with reconciliation obligation |
| Collecting | Report qualification and assertions recorded, or unavailable evidence classified, and cleanup reconciled | Settled |

Publish the observed result under the original attempt ID. An expired collection deadline records incomplete evidence and keeps any unreconciled cleanup obligation open.

Cancel before dispatch by fencing the intent. After possible dispatch, request stop through Terminal and preserve an unresolved obligation until the original owner reports its disposition. An acknowledgement loss stays dispatch pending for reconciliation. Exact replay yields the original observation without another launch. A retry uses a fresh identity after settlement, new authority and resource checks, and remaining policy budget.

The pass gate requires verified success, a matched complete mandatory report, passed applicable assertions and settled cleanup. Record timeout, explicit skip, assertion failure, invalid or missing report and unresolved effects independently so that a partial report cannot obscure any verified terminal outcome.

## Launch and report recovery

Bind the dispatch intent to exact case revisions, candidate and approved execution request digest. The owning journal records a fence and the admitted resource reservation with the intent. On restart, obtain the Terminal observation using the original identity. An authoritative terminal completion receipt may move Dispatch pending directly to Collecting even if no launch acknowledgement survived. Ambiguous outcome blocks any retry or replacement dispatch and retains the reservation. Only authoritative proof of no dispatch, followed by a committed fence, retires a cancelled pending intent without execution.

Keep report attachment separate from process disposition. Bind each parsed report to attempt, case revisions, parser edition and immutable report artifact. An unrelated or stale report leaves the current requirement unfulfilled. At the collection deadline, finalize currently unavailable report evidence as incomplete and retain unresolved cleanup until Terminal and the owning scope attest settlement. If later evidence needs review, submit a separately identified qualification snapshot to [Results](results.md), preserving the published observation.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for Terminal acknowledgement recovery and runner report conformance and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-EXECUTION-T01` | Run one synthetic case that returns an attributable assertion failure and one with verified timeout. | Persist different terminal outcomes and cleanup references. Neither qualifies as passed. |
| `ZIP-TESTING-EXECUTION-T02` | Suppress the Terminal launch reply, repeat the same intent, then reconcile the original with a successful exit and empty required report. | Record one launch, recovered original intent and a blocked result. |

## Acceptance

**ZIP-TESTING-EXECUTION-T01.** Compare a fixture that exits with an assertion failure with one that times out. Persist distinct receipts, and verify each retains cleanup state and neither is reported as passed.

**ZIP-TESTING-EXECUTION-T02.** Lose the launch acknowledgement and verify a repeated request does not launch again. Reconcile the original receipt with successful exit and an empty mandatory report. Verify the attempt remains ineligible for pass.
