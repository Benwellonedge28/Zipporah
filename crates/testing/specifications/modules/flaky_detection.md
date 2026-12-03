# Preserved flaky attempt history

**ZIP-TESTING-FLAKY-DETECTION-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/flaky_detection.rs`

## Boundary and inputs

Permit retries only with a reviewed budget, trusted classification, compatible inputs, applicable deadline and settled preceding attempt. Preserve immutable records for every execution and actual environment. A later passing outcome does not replace the earlier failure.

## Behavior and failure handling

Classify mixed qualified outcomes for comparable inputs as flaky, with counts and applicable policy. A changed fixture, runner or environment is a separate comparison. Flake classification can never satisfy a mandatory stable check unless explicitly qualified by the owning test and release policy.

## History, comparison and retry admission

Group immutable [result records](results.md) by candidate, exact case revision, fixture, runner and parser editions, toolchain, target, seed, effective environment and isolation. Count each attempt identity once. An exact replay reuses its entry. Conflicting evidence about one identity is surfaced for reconciliation. Record timeout, skip, partial, blocked and unresolved attempts with their own counts. Only qualified pass and assertion-failure outcomes enter the mixed-outcome decision.

The retry owner checks the current grant, prior settlement, retry classification, resolved attempt budget, deadline and isolated resources. It charges a slot atomically with the intent for a fresh identity. Concurrent requests for the same retry intent reuse its slot. If the previous dispatch is uncertain or the effective budget or deadline has been reached, admit no additional execution. The classifier is a read-only projection with exact result references and a pinned policy edition. It distinguishes insufficient evidence, same qualified outcome observed and mixed qualified outcomes. Mandatory stability is evaluated separately against the owning review policy.

## Concurrent retry requests and stability projection

The retry intent binds original attempt group, settled predecessor, pinned policy edition and retry ordinal. Atomically check the current predecessor and remaining group budget when inserting a new intent. Replay of the exact intent returns the original retry identity and charge. A competing new intent after the final slot was committed is denied. A changed candidate or comparison field creates a separate group and cannot inherit the prior group's eligibility or history.

For classification consume one current qualified snapshot per attempt identity from [Results](results.md). Preserve prior snapshots for provenance and track unresolved conflicts separately. A confirmed mixed pair remains visible after later passes. Intermediate outcomes and acknowledgement losses contribute no pass or assertion-failure count. Attach both contributing attempt identities to a mixed verdict and apply stability policy to that scoped projection.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for atomic retry admission and policy-specific stability rules and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-FLAKY-DETECTION-T01` | Observe a failed attempt and a qualified pass under one authorized same-input retry. | Preserve both identities and classify mixed outcomes as flaky. |
| `ZIP-TESTING-FLAKY-DETECTION-T02` | Replay the passing receipt, race two final-slot intents, then append an incompatible seed run and a timeout. | Count the pass once and admit exactly one final-slot intent. Neither extra observation makes the mixed pair stable. |

## Acceptance

**ZIP-TESTING-FLAKY-DETECTION-T01.** Record one failed attempt and one passing retry. Verify both remain visible and the case is classified as flaky rather than a clean pass.

**ZIP-TESTING-FLAKY-DETECTION-T02.** Replay a passing receipt and verify it counts once. Submit two requests for the same final retry slot and verify one intent. Add a changed-seed or timed-out attempt and verify neither can turn the original mixed pair into a stable pass.
