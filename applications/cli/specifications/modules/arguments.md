# Strict CLI parsing

**ZIP-CLI-ARGUMENTS-001 · v1.1 · Owner:** Cli maintainers. **Maturity:** D3 file contract draft.

**Planned source:** `applications/cli/src/arguments.rs`

## Required implementation behavior

Decode declared subcommand, workspace, required operands and version. Map count, revision and timeout to checked typed units; reject duplicate singleton options and unexpected fields. No network interaction while parsing.

## Decision and failure order

Preserve occurrence count until duplicate checks finish. A revision accepts nonempty ASCII decimal digits with checked u64 accumulation. Reject signs, whitespace, overflow and missing operands before reading a manifest or contacting the gateway. Do not render rejected values.

## Acceptance

**ZIP-CLI-ARGUMENTS-T01.** Invalid scope and malformed numeric argument have deterministic usage diagnostics.

Check 0 and 18446744073709551615, then reject the successor, duplicate flags with equal values and a missing value. Verify zero gateway calls.

The [offline model](../../../../contracts/acceptance/cli/model.rs) exercises `arguments` as a partial example. Run the full acceptance case against the owning implementation before claiming conformance.

Before D4, review this file against the component's owning API, error and resource contracts. Define any remaining concrete Rust types, dependencies and fixtures at their respective boundaries. Record independent design review and validation before D5.
