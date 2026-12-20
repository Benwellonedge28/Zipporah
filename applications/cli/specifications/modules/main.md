# CLI composition root

**ZIP-CLI-MAIN-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/main.rs`

## Required implementation behavior

Decode request via arguments, set per-command deadline, negotiate local authenticated gateway and dispatch. Follow the [command reference](../../../../documentation/cli/commands.md). With `--json`, emit exactly one result or error record on stdout. Reserve stderr for redacted human diagnostics. Never directly start detached child processes.

## Decision and failure order

Parse before opening IPC. Reject invalid local syntax with exit 2. Resolve the selected workspace, check transport compatibility and authenticate before submission. An unavailable peer before submission gives exit 4. Loss after submission carries the same request ID and an unknown outcome. Do not issue a replacement mutation.

## Acceptance

**ZIP-CLI-MAIN-T01.** With a fake gateway, assert zero connection attempts and exit 2 for invalid usage. For valid input with an unreachable daemon, assert one connection attempt, zero dispatches and exit 4. For a successful invocation, assert one dispatch and exit 0. Capture both streams independently in JSON mode and parse exactly one record from stdout in each case.

Close the connection immediately after the gateway durably accepts a request. Check exactly one submission and query its original receipt after reconnecting.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `main_routing` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
