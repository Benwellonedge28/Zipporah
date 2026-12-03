# DAP bridge

**ZIP-DEBUGGING-ADAPTERS-DAP-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/adapters/dap.rs`

## Boundary and inputs

Bind an enrolled DAP adapter's edition and negotiated capabilities to one exact debug session and owned local target. Bound request, event and response bytes before decoding. Correlate replies to the originating request and verify target and current generation on every observation.

## Behavior and failure handling

Allow only the explicitly enrolled typed commands for the approved application task. Treat events and free text as untrusted evidence. Unrecognized mandatory commands or mismatched target bindings block. Preserve original intent on ambiguous effects and do not turn a response into new attachment permission.

## Acceptance

**ZIP-DEBUGGING-ADAPTERS-DAP-T01.** Inject a synthetic event naming another target and a valid event for the owned fixture. Only the latter enters the scoped observation set and there is no extra attach attempt.
