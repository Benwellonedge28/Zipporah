# Coverage measurement boundary

**ZIP-TESTING-COVERAGE-001 · v1.3 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/coverage.rs`

## Boundary and inputs

Bind measurements to qualified instrumenter, exact candidate, target profile, executed suite and known denominator. Record covered and total units, measured scope and omissions. Keep incompatible units and partial collection separate.

## Behavior and failure handling

Report incomplete when required reports, shards or mappings are unavailable. Combine compatible shard observations by stable unit identity without double counting. Coverage is an evidence dimension with separate acceptance thresholds and cannot replace correctness or security results.

## Unit universe and aggregation

Pin the instrumenter and mapping editions, metric unit kind, exact tree and binary, suite revision, required shard IDs and the qualified unit universe. Map each reported unit to the canonical identity in that universe. Merge compatible shard observations by set union for hit identities. Exact repeated receipts are idempotent. Conflicting data under one shard identity or an unmapped unit blocks completeness.

Report covered and total counts with the named unit, coverage status and missing shard identifiers. An absent denominator or zero eligible units yields an unavailable ratio. A partial measurement may retain provisional counts with explicit scope. Apply any reviewed threshold only to complete comparable measurements. Preserve the correctness gate independently in [results](results.md).

## Completeness and threshold evaluation

Require each expected shard to bind to the same candidate, binary, mapping edition, unit kind and suite revision. Compare observed shard identity against the pinned required set. Merge qualified covered units only when they exist in the exact canonical unit universe. Report conflicting and missing shard IDs and unmapped units explicitly. Exact repeated shards and duplicate hits contribute once.

Keep each metric's covered count and denominator as integer units. A ratio is only qualified with a known nonzero denominator and all required evidence. Use the approved policy's exact ratio comparison at the threshold before display rounding. A partial measurement can show qualified provisional counts and named omissions. It cannot supply a threshold pass. An absent unit mapping must never be converted into zero covered units.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for instrumenter mapping and merge conformance across supported target profiles and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-TESTING-COVERAGE-T01` | Pin two required shards and a three-unit universe. Supply one shard repeating the first unit, with the second shard absent. | Count one covered unit and mark the aggregate partial. No threshold verdict qualifies. |
| `ZIP-TESTING-COVERAGE-T02` | Merge two compatible shards with an overlapping hit, then try an incompatible mapping and a zero-unit universe. Finally evaluate 199 covered out of 200 at an exact threshold of 100 percent. | Count overlapping units once, withhold ratios for the invalid cases, and fail the threshold even if the display rounds to 100 percent. |

## Acceptance

**ZIP-TESTING-COVERAGE-T01.** Report a run with a missing shard and duplicated unit in the visible shard. Verify observed units are counted once and completeness remains partial.

**ZIP-TESTING-COVERAGE-T02.** Supply duplicate hits spanning two shards, then repeat with an incompatible mapping edition or empty eligible universe. Verify union counts for the first input and no qualifying ratio in the latter cases. Evaluate a nonzero complete denominator at a threshold where display rounding would change the verdict.
