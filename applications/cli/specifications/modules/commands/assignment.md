# Assignment command adapter

**ZIP-CLI-COMMANDS-ASSIGNMENT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/assignment.rs`

## Required implementation behavior

Translate create/plan/run/pause/resume/cancel/status/verify with exact typed assignment identity and revision on mutations. Wait cancellation does not implicitly stop detached work.

## Decision and failure order

Persist request identity across lost replies. Reconcile a submitted run before offering a retry. A wait deadline ends local observation only. Ctrl-C during observation gives 130. Only a separate authorized cancellation command may stop detached execution.

## Acceptance

**ZIP-CLI-COMMANDS-ASSIGNMENT-T01.** Stale revision and lost reply preserve command idempotency and real assignment status.

Drop the run acknowledgement, observe the same identity, interrupt the observer and query status. Require one execution and no implicit cancel request.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `assignment` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
