# Rebuild qualification

**ZIP-COMPILATION-REPRODUCIBILITY-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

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

## Comparison record and normalization provenance

Use canonical logical artifact identities from the pinned rule set. Compare the complete set, including retained optional entries when the rule explicitly includes them. Record additions, omissions, type differences and changed content in canonical identity order. An incomplete comparison may report observed differences as provisional. Only a fully evaluated qualified comparison supports a match or a definitive difference.

Record both supervised dispatch identities, both qualified manifests, the comparison plan digest, mode and rule edition. Each normalized entry records original digest, transformation identity and derived digest. The transformation consumes admitted immutable bytes and cannot overwrite either manifest. Failure, incompatible output or unknown transformation provenance makes the normalized comparison insufficient. A fresh exact comparison uses an explicitly selected mode and its own evidence snapshot.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for independent dispatch evidence and each nominated normalization rule and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-REPRODUCIBILITY-T01` | Compare independently dispatched runs with identical inputs and required output digests. Then vary SDK or target while preserving byte equality. | The control pair can qualify an exact match. Each changed input produces an incomparable scope. |
| `ZIP-COMPILATION-REPRODUCIBILITY-T02` | Pass one dispatch under two receipt aliases, then compare two distinct qualified dispatches using a reviewed normalization rule. | The aliases are insufficient evidence. The normalized comparison records only a normalized match and retains the original digests. |

## Acceptance

**ZIP-COMPILATION-REPRODUCIBILITY-T01.** Compare two controlled builds with identical bindings, then change SDK or target. The changed input is a different scope even if file names or digests happen to match.

**ZIP-COMPILATION-REPRODUCIBILITY-T02.** Replay one dispatch under two receipt aliases and verify insufficient evidence. Compare independently dispatched builds in an approved normalized mode and verify that equality produces only a normalized match.
