# Agent command adapter

**ZIP-CLI-COMMANDS-AGENT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/agent.rs`

## Required implementation behavior

List and inspect through scoped read DTOs. Configure takes a bounded manifest and expected revision, and does not grant a new capability through role labels.

## Decision and failure order

Read the manifest once under the input limit. Bind configuration to immutable bytes, agent ID and expected revision. The gateway intersects requested capabilities with live authority before revision comparison. A role name cannot authorize escalation.

## Acceptance

**ZIP-CLI-COMMANDS-AGENT-T01.** Unauthorized agent or capability request receives typed denial.

Submit a disallowed capability and a stale revision together. Expect denial without revealing the current revision. Repeat within scope and expect a conflict.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `agent` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
