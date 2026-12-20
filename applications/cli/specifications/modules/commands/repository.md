# Repository command adapter

**ZIP-CLI-COMMANDS-REPOSITORY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/repository.rs`

## Required implementation behavior

Translate inspect/index/instructions/clone/review into typed gateway commands. Pin requested revision for reads and require approved destination/scope for clone. Never interpolate a command string.

## Decision and failure order

Require a revision for reads and bind the result to the resolved immutable commit. A changed branch after resolution cannot change the result. Validate clone destination and egress before provider contact. Keep path operands as data.

## Typed adapter contract

Use `Clone(source), Inspect(id, revision), Index(id, revision), Instructions(id, revision, path), Review(id, revision)` from the [gateway contract](../../../specifications/gateway.md). Clone uses Create. Index uses Change(n) in addition to its opaque source selector. The remaining requests use Read. Keep the path literal and bind the resolved commit before returning any data. Missing selection is Usage before connection.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::repository` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-REPOSITORY-T01.** Missing revision or unapproved network path denies the relevant operation.

Move the branch during inspection and verify the initial commit. Pass a literal path containing spaces and ensure it remains one operand.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `repository` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
