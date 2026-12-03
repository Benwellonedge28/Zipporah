# DAP bridge

**ZIP-DEBUGGING-ADAPTERS-DAP-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/dap.rs`

## Boundary and inputs

Bind an enrolled DAP adapter's edition and negotiated capabilities to one exact debug session and owned local target. Bound request, event and response bytes before decoding. Correlate replies to the originating request and verify target and current generation on every observation.

## Behavior and failure handling

Allow only the explicitly enrolled typed commands for the approved application task. Treat events and free text as untrusted evidence. Unrecognized mandatory commands or mismatched target bindings block. Preserve original intent on ambiguous effects and do not turn a response into new attachment permission.

## Session-bound protocol observations

Assign each request an opaque correlation identity tied to the owned application session, adapter edition and current attempt generation. Validate the response envelope and qualified event scope before creating an observation. Identical delivery is idempotent. Conflicting evidence remains unqualified and attributable to its request.

Report unsupported capability, malformed response, stale generation and unavailable outcome separately. An interrupted operation keeps its original owner; an event alone never grants a new process operation. Apply bounded redaction before retaining diagnostics.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for protocol correlations, bounded decode and safe evidence fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-ADAPTERS-DAP-T01` | Feed a mock DAP transport one event for a foreign target and one for the enrolled synthetic target in the current generation. | The first is out of scope. Retain exactly one owned observation and zero additional attach effects. |
| `ZIP-DEBUGGING-ADAPTERS-DAP-T02` | Replay the same response twice, then feed a response from a prior session generation under a reused presentation label. | Retain one qualified observation and one stale disposition, without exposing foreign payload text. |

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-DAP-T01.** Inject a synthetic event naming another target and a valid event for the owned fixture. Only the latter enters the scoped observation set and there is no extra attach attempt.

**ZIP-DEBUGGING-ADAPTERS-DAP-T02.** Replay an identical synthetic response, then supply a response carrying an obsolete generation. Verify one observation and one stale-response disposition.
