# Bounded normalized diagnostics

**ZIP-COMPILATION-DIAGNOSTICS-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/diagnostics.rs`

## Boundary and inputs

Parse bounded redacted compiler observations using the versioned enrolled adapter format. Bind codes, severity, source revision and qualified spans to the exact build attempt. Preserve unparsed safe evidence and explicit unsupported, malformed or truncated status.

## Behavior and failure handling

Normalize output deterministically without inventing source locations. Redaction happens before model-visible use. Diagnostics do not replace observed stage exit, artifact verification or cleanup. A partial parser result cannot present completeness. Report byte or record budget exhaustion separately.

## Framing, location and admission

The adapter identifies its format edition and framing rule. Each decoded record carries the build attempt and stage, source tree, stream, record ordinal, severity and code when supplied, and a bounded redacted message. Keep the original record byte range as provenance metadata without retaining sensitive bytes in the normalized report. A source span is present only when the referenced path belongs to the pinned source snapshot and the adapter's coordinate scheme can be validated. Preserve unknown location separately from a verified location of zero length.

Process arbitrary chunk boundaries under admitted byte and record budgets. Emit a record only after its framing validates. A bounded trailing fragment waits for more data while the stream is open. A fragment at finalization is incomplete unless the enrolled format explicitly permits that ending. Record unsupported format, malformed input and budget exhaustion independently. Determine completeness only after finalization and preserve all earlier qualified records. Apply the redaction boundary to fallback fragments and structured fields before storing or emitting them. Cancelled decode retains the safe prefix and its incomplete status. The [build attempt](build.md) retains stage and Terminal receipt ownership.

## Chunk ordering and source intervals

Bind each input stream to the build attempt, stage, adapter format edition and the owning supervisor stream identity. The collector supplies the original byte interval for each chunk. Accept exact replay of the same interval and bytes without re-emitting records. A gap, overlapping inconsistent bytes or stream identity mismatch blocks completeness. With no qualified ordering and replay evidence, decoded records can only be retained as partial observations.

Frame complete records before decoding text and validate spans in the coordinate scheme declared by the exact adapter edition. Convert to repository-relative byte intervals only when the pinned source can be resolved and the start and end are within its bounds. Record an unknown location if conversion is ambiguous. Persist only authorized redacted fields and bounded provenance metadata. Finalization after a malformed frame or gap preserves already qualified prefix records without establishing a complete stage report.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for framing and source-coordinate fixtures for each enrolled adapter and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-DIAGNOSTICS-T01` | Supply one complete framed record followed by a truncated record and no terminal receipt. | Retain the first normalized record, report incomplete or malformed decoding, and withhold stage success. |
| `ZIP-COMPILATION-DIAGNOSTICS-T02` | Use two benign records, including `café`, and replay at every byte split. Then admit only the first record's byte range. | Every full stream produces the same records and verified spans. The bounded run reports an incomplete safe prefix. |

## Acceptance

**ZIP-COMPILATION-DIAGNOSTICS-T01.** Cut off a synthetic structured compiler report midway. Verify partial or invalid diagnostic status, preserved safe evidence and no inferred success from remaining records.

**ZIP-COMPILATION-DIAGNOSTICS-T02.** Decode the same benign framed report across every split point, including inside a UTF-8 field. Verify identical safe records and valid spans. Exhaust the budget before the final frame and verify the safe prefix is explicitly incomplete.
