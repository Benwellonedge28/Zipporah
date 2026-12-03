# Scoped breakpoint requests

**ZIP-DEBUGGING-BREAKPOINT-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/breakpoint.rs`

## Boundary and inputs

Bind approved breakpoint request to exact candidate build, source symbol or range, owned process and current session generation. Use only qualified adapter modes in the local application fixture. A symbolic request has no effect until verified against actual executable revision.

## Behavior and failure handling

Record accepted breakpoint identity and scoped observation separately from the request. An unsupported location, revised program or stale session requires new validation. Remove only session-owned breakpoints. Uncertain control result retains its original identity for reconciliation.

## Location and control receipts

Represent a breakpoint by the qualified source mapping, exact binary and owned session generation. Resolve a requested location within the pinned application snapshot. A verified removal names only the breakpoint previously acquired by this session.

Keep requested, applied, removed, rejected and unresolved outcomes explicit. Carry verified current ownership and the original intent through cancellation or loss of contact. A new session generation invalidates prior location qualification.

## Versioned requests and recorded removal

Each request binds the exact owned application session, candidate binary, source mapping revision and normalized location evidence. Applying or removing a breakpoint uses the session's original operation intent. A removal references the applied receipt in that session. A display label or matching textual location cannot identify a breakpoint in another generation.

On repeated delivery of the same request, return its recorded outcome. If the adapter cannot prove whether application or removal occurred, retain the pending obligation and reconcile only through the owning session. A generation change fences new control actions under the stale binding. Cleanup of already applied breakpoints remains with their original owner.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for location qualification and original-intent receipt fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-BREAKPOINT-T01` | Resolve a breakpoint for approved synthetic binary B1, then submit its request against B2 and against an unrelated target. | Neither request produces a control effect. Retain original binding identity. |
| `ZIP-DEBUGGING-BREAKPOINT-T02` | Keep source line text and display name while replacing only the qualified source mapping. | The earlier location is stale and is never applied. |

## Acceptance

**ZIP-DEBUGGING-BREAKPOINT-T01.** Change the synthetic build after resolving a location. Verify the old breakpoint request cannot affect the new build or an unrelated target.

**ZIP-DEBUGGING-BREAKPOINT-T02.** Replace the source mapping while preserving the source line and build display name. Verify the old location cannot be applied.
