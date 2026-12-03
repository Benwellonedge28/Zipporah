# Pinned end-to-end scenario

**ZIP-TESTING-END-TO-END-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/end_to_end.rs`

## Boundary and inputs

Pin an approved workflow, candidate, fixtures, versioned runner, required steps and expected receipts. Use a disposable scoped environment. Each protected external action still requires a separate exact approved effect scope. Mark simulated, local and live observations explicitly.

## Behavior and failure handling

Verify ordering and visible settlement through the owning journals. On interruption retain the original step identity and reconcile before resuming dependent work. A simulated run cannot validate unobserved live behavior. Stop at any unknown mandatory result without turning it into a pass.

## Scenario dependencies and evidence

Pin step identities, ordering, required observations and dependency class for each approved synthetic workflow. Issue each step through its composed owner under the original step intent. The scenario reads results and settlement receipts with exact candidate, dependency and step binding.

On restart project completed steps from qualified receipts. Reconcile an uncertain step with its owner before launching dependents. A blocked mandatory step leaves the workflow ineligible for pass. Dispose of fixture resources only under their original owners.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for workflow order, receipt scope and reconciliation fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-END-TO-END-T01.** Lose a synthetic provider reply after its confirmed effect. Resume from the durable checkpoint and observe one effect and one matching receipt, with no repeated dispatch.

**ZIP-TESTING-END-TO-END-T02.** Offer a successful mock receipt for an otherwise identical local step. Verify the dependent gate remains blocked because the dependency class differs.
