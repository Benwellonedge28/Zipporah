# Rebuild qualification

**ZIP-COMPILATION-REPRODUCIBILITY-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/reproducibility.rs`

## Boundary and inputs

Define a bounded comparison between exact reviewed source, dependency graph, toolchain, environment, target and output manifest. Pin comparison mode and any approved normalization before running independent attempts. Carry actual provenance for both candidate and comparison observations.

## Behavior and failure handling

Accept exact reproducibility only when required output digests match under qualified equivalent inputs. An approved normalized comparison records its narrower claim and transformation evidence. Missing or mismatched environment prevents direct conclusions. A successful single build or cache hit does not prove independent reproduction.

## Comparison key and outcomes

Derive the equivalence key from source tree, resolved dependency graph and locks, toolchain and adapter editions, target, features, semantic arguments, effective environment and declared artifact rules. Pin the comparison mode and normalization rule digest alongside it. Execution IDs and output locations identify attempts independently and are excluded from the equivalence key unless the plan declares them semantic inputs.

Compare manifests only after [qualification](verification.md) and validate distinct, independently dispatched rebuild receipts from the supervised execution owner. A cache lookup, repeated receipt or reused staged output gives insufficient evidence. Match entries by declared logical artifact identity and type. Compare original digests in exact mode. In normalized mode compare transformation output digests and retain the original digests and transformation evidence. Store a bounded ordered difference set and an explicit truncation marker.

| Inputs and evidence | Comparison result |
| --- | --- |
| Different equivalence keys | Incomparable |
| Missing qualification, independent dispatch or transformation evidence | Insufficient evidence |
| Comparable manifests differ in the selected mode | Different output |
| Comparable manifests match in the selected mode | Exact match or normalized match, according to the pinned mode |

The comparison records evidence references and mode without changing either immutable manifest. Charge manifest traversal and optional normalization to the admitted comparison budget. Cancellation or exhaustion before completion produces insufficient evidence with a partial comparison reference.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for independent dispatch evidence and each nominated normalization rule and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-REPRODUCIBILITY-T01.** Compare two controlled builds with identical bindings, then change SDK or target. The changed input is a different scope even if file names or digests happen to match.

**ZIP-COMPILATION-REPRODUCIBILITY-T02.** Replay one dispatch under two receipt aliases and verify insufficient evidence. Compare independently dispatched builds in an approved normalized mode and verify that equality produces only a normalized match.
