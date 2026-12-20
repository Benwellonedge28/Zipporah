# Local initialization request

**ZIP-CLI-COMMANDS-INIT-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/init.rs`

## Required implementation behavior

Send the optional profile and selected workspace to the authorized gateway. The gateway resolves an omitted profile through approved configuration and checks the data root before staging atomic creation. The CLI never writes the selector or initializes a store directly. Repeated identical init returns existing initialized state. Incompatible existing content is a conflict.

## Decision and failure order

Check current authority before receipt lookup. Bind the request to the resolved workspace and profile generation. A retry after defaults change must consult the original selection. A changed explicit profile under the same identity is a conflict. Deny a missing mandatory profile before any staging.

## Acceptance

**ZIP-CLI-COMMANDS-INIT-T01.** Use a fake gateway to verify the CLI forwards an explicit profile unchanged and preserves absence when omitted. Deny an unauthorized root without creating files. Interrupt the gateway before and after selector activation and retry with the same identity. Verify one complete generation or the prior state, exit 6 on incompatible content and no remote access.

Lose the acknowledgement after selector publication and change the default profile before replay. Verify no second generation and no silent profile change.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `init` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
