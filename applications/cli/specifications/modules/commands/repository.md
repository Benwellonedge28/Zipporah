# Repository command adapter

**ZIP-CLI-COMMANDS-REPOSITORY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/repository.rs`

## Required implementation behavior

Translate inspect/index/instructions/clone/review into typed gateway commands. Pin requested revision for reads and require approved destination/scope for clone. Never interpolate a command string.

## Decision and failure order

Require a revision for reads and bind the result to the resolved immutable commit. A changed branch after resolution cannot change the result. Validate clone destination and egress before provider contact. Keep path operands as data.

## Acceptance

**ZIP-CLI-COMMANDS-REPOSITORY-T01.** Missing revision or unapproved network path denies the relevant operation.

Move the branch during inspection and verify the initial commit. Pass a literal path containing spaces and ensure it remains one operand.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `repository` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
