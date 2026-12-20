# Security command adapter

**ZIP-CLI-COMMANDS-SECURITY-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/commands/security.rs`

## Required implementation behavior

List authorized redacted decisions and audit, or submit scope-specific revocation with current revision. Show actual effect receipt and never print raw credential state.

## Decision and failure order

Use current authority even for receipt reads. Revocation checks expected revision and advances the grant epoch atomically with the receipt. Fence new effects at the new epoch and reconcile already submitted operations independently.

## Typed adapter contract

Use `Audit(scope), Permissions(scope), Revoke(grant)` from the [gateway contract](../../../specifications/gateway.md). Use Read for queries and Change(n) for revocation. Return the opaque effect reference on commit. Check the new epoch before every later query or replay. Never return a prior receipt to a caller fenced by that revocation.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../../contracts/acceptance/cli/adapters.rs) named `adapters::security` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-COMMANDS-SECURITY-T01.** Revocation race denies the next privileged operation and retained audit metadata is redacted.

Race an old grant against revocation. Replay both a known and a new command after the epoch changes. Neither may expose protected data or create a new effect.

The [offline model](../../../../../contracts/acceptance/cli/model.rs) exercises `security` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
