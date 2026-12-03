# Pinned end-to-end scenario

**ZIP-TESTING-END-TO-END-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/end_to_end.rs`

## Boundary and inputs

Pin an approved workflow, candidate, fixtures, versioned runner, required steps and expected receipts. Use a disposable scoped environment. Each protected external action still requires a separate exact approved effect scope. Mark simulated, local and live observations explicitly.

## Behavior and failure handling

Verify ordering and visible settlement through the owning journals. On interruption retain the original step identity and reconcile before resuming dependent work. A simulated run cannot validate unobserved live behavior. Stop at any unknown mandatory result without turning it into a pass.

## Acceptance

**ZIP-TESTING-END-TO-END-T01.** Lose a synthetic provider reply after its confirmed effect. Resume from the durable checkpoint and observe one effect and one matching receipt, with no repeated dispatch.
