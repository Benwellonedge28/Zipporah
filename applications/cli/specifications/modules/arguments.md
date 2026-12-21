# Strict CLI parsing

**ZIP-CLI-ARGUMENTS-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D4 candidate for the offline CLI adapter. Service integration and independent review remain open.

**Planned source:** `applications/cli/src/arguments.rs`

## Required implementation behavior

Decode declared subcommand, workspace, required operands and version. Map count, revision and timeout to checked typed units; reject duplicate singleton options and unexpected fields. No network interaction while parsing.

## Decision and failure order

Preserve occurrence count until duplicate checks finish. The numeric record precondition `--expected-revision` accepts nonempty ASCII decimal digits with checked u64 accumulation. Reject signs, whitespace, overflow and missing operands before reading a manifest or contacting the gateway. Do not render rejected values.

## Borrowed interface proposal

Use the [compilable grammar](../../../../contracts/acceptance/cli/arguments.rs) for the proposed command variants, option types and lifetimes. The call `parse<'a>(args: &[&'a str], budget: usize) -> Result<Invocation<'a>, Usage>` borrows UTF-8 operands for the invocation. It never opens a file, starts a process or resolves authority. The caller supplies a finite admitted byte allowance. Charge each token by its UTF-8 byte length plus one separator before shape validation. Reject overflow or excess as TooLarge. No positional argument storage grows with the input.

Keep repository `--revision` as an opaque selector so a commit ID never passes through the numeric record parser. Resolve the selector in the repository gateway before any read. Reject an extra family-specific option, repeated singleton or a missing required value. Preserve a path with spaces as one operand. An invalid argument yields exit 2 and no connection. Validate IDs, scope, expected revision applicability and current grant against the typed gateway before dispatch.

## Typed adapter contract

Use `parse(args, budget) -> Result<Invocation, Usage>` from the [gateway contract](../../specifications/gateway.md). The budget includes one byte per token separator. Reject whitespace-only scopes before handing control to the gateway. Unknown scope identifiers remain an authorization decision. Preserve all u64 values including zero until the service applies revision semantics.

The shared contract defines lifetimes, admission, identity, exit mapping and cleanup. The [adapter test](../../../../contracts/acceptance/cli/adapters.rs) named `adapters::arguments` runs through invoke with a synthetic port. Run the gateway suite from the repository root as described in the shared contract. Keep the service checks below as integration requirements.

## Acceptance

**ZIP-CLI-ARGUMENTS-T01.** Invalid scope and malformed numeric argument have deterministic usage diagnostics.

Check 0 and 18446744073709551615, then reject the successor, duplicate flags with equal values and a missing value. Verify zero gateway calls.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `arguments` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.
