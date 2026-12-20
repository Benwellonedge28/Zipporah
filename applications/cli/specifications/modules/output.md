# Stable response formatting

**ZIP-CLI-OUTPUT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/output.rs`

## Required implementation behavior

Serialize one result or diagnostic by mode. Distinguish queued, committed, unknown and terminal statuses, preserve exit mapping, and prohibit credential/log dumping in either mode.

## Decision and failure order

Choose the output mode once. Serialize only public fields into an admitted buffer. Finish the record before writing, append one newline and check flush. On partial write, never append a second record or reissue an operation. Preserve the request ID for reconciliation and fail the invocation.

## Acceptance

**ZIP-CLI-OUTPUT-T01.** Golden fixtures compare machine output and exit codes without secret fields.

Inject short write and flush failure after a committed mutation. The recorded receipt must survive. Put a synthetic private sentinel in provider diagnostics and assert absence on both streams.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `output` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
