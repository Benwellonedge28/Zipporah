# Security command adapter

**ZIP-CLI-COMMANDS-SECURITY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/commands/security.rs`

## Required implementation behavior

List authorized redacted decisions and audit, or submit scope-specific revocation with current revision. Show actual effect receipt and never print raw credential state.

## Decision and failure order

Use current authority even for receipt reads. Revocation checks expected revision and advances the grant epoch atomically with the receipt. Fence new effects at the new epoch and reconcile already submitted operations independently.

## Acceptance

**ZIP-CLI-COMMANDS-SECURITY-T01.** Revocation race denies the next privileged operation and retained audit metadata is redacted.

Race an old grant against revocation. Replay both a known and a new command after the epoch changes. Neither may expose protected data or create a new effect.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `security` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
