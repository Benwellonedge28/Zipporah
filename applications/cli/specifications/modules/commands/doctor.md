# Capability diagnostics request

**ZIP-CLI-COMMANDS-DOCTOR-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/doctor.rs`

## Required implementation behavior

Query read-only schema, hardware, storage, isolation and listener state. Report unavailable controls separately from failures and preserve observed revisions.

## Decision and failure order

Separate probe availability from readiness. A missing required control prevents readiness even if all optional adapters respond. Keep denied observations redacted. Do not acquire writer locks, install components or start a listener as part of a probe.

## Acceptance

**ZIP-CLI-COMMANDS-DOCTOR-T01.** Optional backend unavailable does not imply core readiness if required isolation is missing.

Compare a missing optional model adapter with a missing required isolation control. Verify the latter reports unavailable and neither changes the workspace revision.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `doctor` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
