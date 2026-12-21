# CLI composition root

**ZIP-CLI-MAIN-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/main.rs`

## Required implementation behavior

Decode request via arguments, set per-command deadline, negotiate local authenticated gateway and dispatch. Follow the [command reference](../../../../documentation/cli/commands.md). With `--json`, emit exactly one result or error record on stdout. Reserve stderr for redacted human diagnostics. Never directly start detached child processes.

## Decision and failure order

Parse before opening IPC. Reject invalid local syntax with exit 2. Resolve the selected workspace, check transport compatibility and authenticate before submission. An unavailable peer before submission gives exit 4. Loss after submission carries the same request ID and an unknown outcome. Do not issue a replacement mutation.

## Typed adapter contract

Use `invoke(args, budget, workspace, id, gateway, streams) -> u8` from the [gateway contract](../../specifications/gateway.md). Borrow the gateway exclusively for one invocation. Select JSON mode before any submission, including for malformed commands. Supply separate writers and bounded scratch. Call connect only after prepare succeeds. A connection failure prevents submit. Return the mapped status only after the record flush succeeds.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../contracts/acceptance/cli/adapters.rs) named `adapters::main` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-MAIN-T01.** With a fake gateway, assert zero connection attempts and exit 2 for invalid usage. For valid input with an unreachable daemon, assert one connection attempt, zero dispatches and exit 4. For a successful invocation, assert one dispatch and exit 0. Capture both streams independently in JSON mode and parse exactly one record from stdout in each case.

Close the connection immediately after the gateway durably accepts a request. Check exactly one submission and query its original receipt after reconnecting.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `main_routing` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
