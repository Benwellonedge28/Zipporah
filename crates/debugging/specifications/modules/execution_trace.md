# Ordered observed trace

**ZIP-DEBUGGING-EXECUTION-TRACE-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/execution_trace.rs`

## Boundary and inputs

Collect bounded typed events and observed sequence bound to the owned session, attempt, target process and exact candidate. Track trace coverage, adapter edition and missing segments. Preserve event order within the declared observation domain.

## Behavior and failure handling

Classify overflow and gaps explicitly, and never fill missing history by inference. Use the admitted byte, item and time budget, redacting sensitive content before retaining or exporting. Summaries reference exact evidence, and neither events nor output text authorize new commands.

## Acceptance

**ZIP-DEBUGGING-EXECUTION-TRACE-T01.** Remove one event and exhaust the capture budget. Verify the trace is incomplete and cannot prove ordered absence or complete execution.
