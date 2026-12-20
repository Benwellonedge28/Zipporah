# Agent command adapter

**ZIP-CLI-COMMANDS-AGENT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/agent.rs`

## Required implementation behavior

List and inspect through scoped read DTOs. Configure takes a bounded manifest and expected revision, and does not grant a new capability through role labels.

## Decision and failure order

Read the manifest once under the input limit. Bind configuration to immutable bytes, agent ID and expected revision. The gateway intersects requested capabilities with live authority before revision comparison. A role name cannot authorize escalation.

## Typed adapter contract

Use `Agents, Agent(id), Configure(id, file)` from the [gateway contract](../../../specifications/gateway.md). List and inspect are reads. Configure carries Change(n). Never send a role label in place of the manifest reference. Denied must hide revision and manifest details even on stale input.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::agent` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-AGENT-T01.** Unauthorized agent or capability request receives typed denial.

Submit a disallowed capability and a stale revision together. Expect denial without revealing the current revision. Repeat within scope and expect a conflict.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `agent` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
