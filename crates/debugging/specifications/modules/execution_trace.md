# Ordered observed trace

**ZIP-DEBUGGING-EXECUTION-TRACE-001 · v1.2 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/execution_trace.rs`

## Boundary and inputs

Collect bounded typed events and observed sequence bound to the owned session, attempt, target process and exact candidate. Track trace coverage, adapter edition and missing segments. Preserve event order within the declared observation domain.

## Behavior and failure handling

Classify overflow and gaps explicitly, and never fill missing history by inference. Use the admitted byte, item and time budget, redacting sensitive content before retaining or exporting. Summaries reference exact evidence, and neither events nor output text authorize new commands.

## Sequence, gaps and capture ownership

Bind each event to the enrolled adapter edition, attempt, exact binary and source revision, owned observation domain, sequence and typed payload. Order by verified sequence within a domain. A display order across independent domains is deterministic presentation only. Deduplicate exact replays and retain conflicting sequence observations as integrity issues. Preserve known missing ranges when the adapter can prove their bounds and a separate unknown-gap marker otherwise.

Record closure and completeness per domain. A closed stream with an unresolved gap, cancellation, adapter loss or an exhausted capture budget remains incomplete. Preserve the allowed redacted prefix and reason. [Session](session.md) owns capture lifecycle. Later consumers can cite evidence intervals with qualified order and must preserve uncertainty outside those intervals.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for sequence protocols, bounded capture and redacted replay fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-DEBUGGING-EXECUTION-TRACE-T01.** Remove one event and exhaust the capture budget. Verify the trace is incomplete and cannot prove ordered absence or complete execution.

**ZIP-DEBUGGING-EXECUTION-TRACE-T02.** Interleave two owned synthetic event streams and replay one event, then supply conflicting data for that sequence. Verify idempotent replay, explicit conflict and no inferred ordering across domains.
