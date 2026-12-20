# Workflow command adapter

**ZIP-CLI-COMMANDS-WORKFLOW-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/workflow.rs`

## Required implementation behavior

Validate or pin a strict definition before run; provide immutable execution ID for replay. Unknown effects never replay blindly.

## Decision and failure order

Bound the input before parsing. Resolve unique node identities and edges before cycle checks. Bind execution to the validated graph digest. On replay reconcile unknown external effects before scheduling successors.

## Typed adapter contract

Use `Workflow(verb, operand)` from the [gateway contract](../../../specifications/gateway.md). Use Read for validate, Create for run and Change(n) for replay. Validation failure yields Failed before scheduling. A queued receipt names accepted work only. The two-node example pins the selected edges before a simulated replacement. General graph validation belongs to the workflow service.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::workflow` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-WORKFLOW-T01.** Malformed graph produces validation error and no external effects.

Use a two-node cycle and a missing endpoint as separate inputs. Require zero scheduled nodes. Replace a validated file before dispatch and verify only the pinned graph can run.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `workflow` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
