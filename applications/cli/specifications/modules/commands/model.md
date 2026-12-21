# Model command adapter

**ZIP-CLI-COMMANDS-MODEL-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/model.rs`

## Required implementation behavior

Translate manifest lookup, import/download, load/unload and benchmark into typed model operations. Network downloads and hardware leases are separately approved.

## Decision and failure order

Separate local import authority from download, activation and device admission. Verify an approved local artifact before registration. A download denial cannot switch providers or trigger a model load.

## Typed adapter contract

Use `Model(verb, operand)` from the [gateway contract](../../../specifications/gateway.md). Search uses Read. Import and download use Create. Load, unload and benchmark require Change(n). The peer treats an artifact reference, a provider reference and a device lease as distinct inputs. A denied load leaves registration intact.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::model` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-MODEL-T01.** Offline import succeeds from approved local file while unapproved download is denied.

Import locally while offline, then request download and load without leases. Preserve the registered artifact, with zero outbound calls and zero device allocations.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `model` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
