# Assignment command adapter

**ZIP-CLI-COMMANDS-ASSIGNMENT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/assignment.rs`

## Required implementation behavior

Translate create/plan/run/pause/resume/cancel/status/verify with exact typed assignment identity and revision on mutations. Wait cancellation does not implicitly stop detached work.

## Decision and failure order

Persist request identity across lost replies. Reconcile a submitted run before offering a retry. A wait deadline ends local observation only. Ctrl-C during observation gives 130. Only a separate authorized cancellation command may stop detached execution.

## Typed adapter contract

Use `Create(file), Assignment(verb, id)` from the [gateway contract](../../../specifications/gateway.md). Create carries Create, status carries Read and all other verbs carry Change(n). Forward wait only on run. A queued receipt is evidence of acceptance only. After Unknown use the receipt lookup under the original identity. The test simulates a matching authorized replay at a deduplicating peer and interrupted observation.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::assignment` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-ASSIGNMENT-T01.** Stale revision and lost reply preserve command idempotency and real assignment status.

Drop the run acknowledgement, observe the same identity, interrupt the observer and query status. Require one execution and no implicit cancel request.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `assignment` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
