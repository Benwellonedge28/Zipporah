# Bounded stack observations

**ZIP-DEBUGGING-STACK-TRACE-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/stack_trace.rs`

## Boundary and inputs

Read a bounded ordered frame sequence from the verified owned application session. Bind exact binary and symbol edition, candidate, event identity and mapping scope. Resolve only qualified symbols and authorized source positions. Keep frame count and display budgets independent.

## Behavior and failure handling

Report unresolved, truncated and unavailable frames explicitly. Do not infer a source file from incompatible symbols or a display string. Store redacted observations as inputs to later analysis. A stack trace cannot establish attachment authority or complete execution history.

## Frame identity and resolution

Represent each frame by the owned event, thread identity, frame order, binary digest and adapter and symbol editions. Only map to a qualified repository-relative position after verifying both symbol-to-binary and source-to-candidate evidence. Preserve known raw frame identity through safe opaque references when a mapping is unavailable. Mark symbol mismatch separately from a frame omitted by the depth budget.

Emit frames in verified stack order with separate frame completeness and display truncation markers. Capture and resolve within admitted limits. Preserve the redacted qualified prefix after cancellation or an adapter error and mark the observation incomplete. [Execution trace](execution_trace.md) provides the owning event and [variable inspection](variable.md) requires the matching frame and current scope.

## Frame observation and display projection

A captured frame binds exact stopped event, binary, thread, frame ordinal, adapter edition and selected symbol evidence. Reject a frame falsely associated with another stopped event. Mark unresolved name or source mapping independently from captured order. A comparison of display strings cannot supply qualified symbol-to-binary or source-to-candidate evidence.

Project only authorized observed frames in verified order. A capture budget can omit frames from the underlying evidence. A smaller display budget changes only the projection and carries its own truncation state. Any follow-up inspection uses the currently qualified frame and event under [variable inspection](variable.md). An older display reference does not reopen live access.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for mapping qualification and independent capture and display budgets and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-STACK-TRACE-T01` | Observe two ordered synthetic frames, one with qualified symbol mapping and one unmapped. Replace the symbol edition without changing the frame label. | Retain qualified attribution only for the original matching frame and mark unknown or mismatch explicitly. |
| `ZIP-DEBUGGING-STACK-TRACE-T02` | Reduce only the display frame budget. Separately replace the source mapping while keeping the symbol label. | Capture identity and length stay intact; the display marks truncation. Changed mapping withholds source attribution. |

## Acceptance

**ZIP-DEBUGGING-STACK-TRACE-T01.** Resolve one synthetic known frame and one unknown one under exact binary scope. Preserve unknown attribution. Swap symbol revision and confirm the older mapping is rejected.

**ZIP-DEBUGGING-STACK-TRACE-T02.** Reduce the display budget without changing the captured frame set and verify only the projection truncates. Change the source mapping while preserving the symbol label and verify attribution is withheld.
