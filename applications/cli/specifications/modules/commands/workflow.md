# Workflow command adapter

**ZIP-CLI-COMMANDS-WORKFLOW-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/workflow.rs`

## Required implementation behavior

Validate or pin a strict definition before run; provide immutable execution ID for replay. Unknown effects never replay blindly.

## Decision and failure order

Bound the input before parsing. Resolve unique node identities and edges before cycle checks. Bind execution to the validated graph digest. On replay reconcile unknown external effects before scheduling successors.

## Acceptance

**ZIP-CLI-COMMANDS-WORKFLOW-T01.** Malformed graph produces validation error and no external effects.

Use a two-node cycle and a missing endpoint as separate inputs. Require zero scheduled nodes. Replace a validated file before dispatch and verify only the pinned graph can run.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `workflow` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
