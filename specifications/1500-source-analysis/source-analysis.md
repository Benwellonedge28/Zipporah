# Source analysis

**Contract version** 1.1 candidate. Master design §71.

## Contract

Index keys use repository identity, Git object digest, grammar digest and analyzer version. Definitions/references use snapshot-relative byte ranges and symbol keys. Unknown languages receive text fallback and explicit capability flags.

## Execution and integration

Parse within resource limits, store diagnostics for invalid syntax, and update changed objects plus affected dependency projections. Keep observed, inferred and unresolved facts distinct. A partial projection cannot replace an active complete generation. Compare incremental results with a clean rebuild of the same target and profile.

## Verification

Run invalid syntax, non-UTF-8 and unavailable grammar fixtures. Confirm incremental results match a fresh index for unchanged parser version.

Use the [synthetic acceptance fixtures](../../contracts/acceptance/source-analysis/analysis-fixtures.json) for original offsets, text-only fallback, deterministic invalidation and explicit graph uncertainty. Native adapter qualification requires separate observations in the intended environment. Capture exact inputs, configured limits, actual result, policy revision and the evidence reference. Map applicable release requirements from [REQUIREMENTS.md](../../REQUIREMENTS.md).



## Implementing components

- [source-analysis crate design](../../crates/source-analysis/DESIGN.md)
- [repository crate design](../../crates/repository/DESIGN.md)
