# Stable response formatting

**ZIP-CLI-OUTPUT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/output.rs`

## Required implementation behavior

Serialize one result or diagnostic by mode. Distinguish queued, committed, unknown and terminal statuses, preserve exit mapping, and prohibit credential/log dumping in either mode.

## Decision and failure order

Choose the output mode once. Serialize only public fields into an admitted buffer. Finish the record before writing, append one newline and check flush. On partial write, never append a second record or reissue an operation. Preserve the request ID for reconciliation and fail the invocation.

## Typed adapter contract

Use `render(target, scratch, json, id, result) -> io::Result<()>` from the [gateway contract](../../specifications/gateway.md). The result is Result<Receipt, Failure>. Emit status, request_id, state, revision and optional effect_receipt using the exact result_type envelope in the gateway example. On failure emit only code, request_id, summary and retryable. Human output has space-separated ID, state and revision on success or ID and code on failure. Return the first I/O error to invoke.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../contracts/acceptance/cli/adapters.rs) named `adapters::output` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-OUTPUT-T01.** Golden fixtures compare machine output and exit codes without secret fields.

Inject short write and flush failure after a committed mutation. The recorded receipt must survive. Put a synthetic private sentinel in provider diagnostics and assert absence on both streams.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `output` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
