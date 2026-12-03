# Bounded normalized diagnostics

**ZIP-COMPILATION-DIAGNOSTICS-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/diagnostics.rs`

## Boundary and inputs

Parse bounded redacted compiler observations using the versioned enrolled adapter format. Bind codes, severity, source revision and qualified spans to the exact build attempt. Preserve unparsed safe evidence and explicit unsupported, malformed or truncated status.

## Behavior and failure handling

Normalize output deterministically without inventing source locations. Redaction happens before model-visible use. Diagnostics do not replace observed stage exit, artifact verification or cleanup. A partial parser result cannot present completeness. Report byte or record budget exhaustion separately.

## Framing, location and admission

The adapter identifies its format edition and framing rule. Each decoded record carries the build attempt and stage, source tree, stream, record ordinal, severity and code when supplied, and a bounded redacted message. Keep the original record byte range as provenance metadata without retaining sensitive bytes in the normalized report. A source span is present only when the referenced path belongs to the pinned source snapshot and the adapter's coordinate scheme can be validated. Preserve unknown location separately from a verified location of zero length.

Process arbitrary chunk boundaries under admitted byte and record budgets. Emit a record only after its framing validates. A bounded trailing fragment waits for more data while the stream is open. A fragment at finalization is incomplete unless the enrolled format explicitly permits that ending. Record unsupported format, malformed input and budget exhaustion independently. Determine completeness only after finalization and preserve all earlier qualified records. Apply the redaction boundary to fallback fragments and structured fields before storing or emitting them. Cancelled decode retains the safe prefix and its incomplete status. The [build attempt](build.md) retains stage and Terminal receipt ownership.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for framing and source-coordinate fixtures for each enrolled adapter and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-DIAGNOSTICS-T01.** Cut off a synthetic structured compiler report midway. Verify partial or invalid diagnostic status, preserved safe evidence and no inferred success from remaining records.

**ZIP-COMPILATION-DIAGNOSTICS-T02.** Decode the same benign framed report across every split point, including inside a UTF-8 field. Verify identical safe records and valid spans. Exhaust the budget before the final frame and verify the safe prefix is explicitly incomplete.
