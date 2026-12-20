# Capability diagnostics request

**ZIP-CLI-COMMANDS-DOCTOR-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/doctor.rs`

## Required implementation behavior

Query read-only schema, hardware, storage, isolation and listener state. Report unavailable controls separately from failures and preserve observed revisions.

## Decision and failure order

Separate probe availability from readiness. A missing required control prevents readiness even if all optional adapters respond. Keep denied observations redacted. Do not acquire writer locks, install components or start a listener as part of a probe.

## Typed adapter contract

Use `Doctor, Status` from the [gateway contract](../../../specifications/gateway.md). Both use Read. A mandatory probe failure returns Unavailable. An optional absence leaves the observed revision intact. A live diagnostic payload must preserve the per-control breakdown separately from the public status envelope.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::doctor` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-DOCTOR-T01.** Optional backend unavailable does not imply core readiness if required isolation is missing.

Compare a missing optional model adapter with a missing required isolation control. Verify the latter reports unavailable and neither changes the workspace revision.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `doctor` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
