# Testing durable records

**ZIP-TESTING-RECORDS-001 · v1.0 · Owner:** Testing maintainers. **Maturity:** D4 candidate. Proposed record schemas.

These records preserve exact test identity from planning through qualification and reporting. Use the [implementation interfaces](implementation-interfaces.md), [persistence standard](../../../PERSISTENCE_STANDARD.md) and [compatibility standard](../../../COMPATIBILITY_STANDARD.md). The composed journal owns transactions and storage durability.

## Authoritative records

| Family and key components | Required payload in field order | Writer and condition |
| --- | --- | --- |
| Test plan by suite scope and plan digest | candidate tree, ordered case revision references, fixture and policy references, runner and parser editions, seed, isolation proof requirements, required report bindings | Suite seals after discovery and dependency validation |
| Attempt by candidate, case revision and attempt ID | plan digest, original intent reference, approved runner identity, authority and reservation references, runtime disposition, optional Terminal receipt | Execution journals prior to dispatch, then updates under expected revision |
| Result snapshot by attempt and evidence digest | optional predecessor snapshot, terminal evidence reference, report qualification, assertion verdict, cleanup state, ordered evidence references | Results appends after checking exact scope and ownership |
| Retry claim by comparison group and retry ordinal | predecessor attempt, retry intent, policy edition, durable charge, fresh attempt identity | Retry owner commits the claim and the charge together |
| Report view by candidate, plan and view digest | evidence cutoff, filter and ordering binding, policy edition, aggregate evidence reference | Reporting pins a read-only view. Retention follows owning data policy. |

All identities use the canonical representation declared by their owner. Frame variable-width identity or reference bytes with unsigned 64-bit big-endian lengths. Use explicit one-byte presence tags for optional fields. Ordered lists use a 64-bit element count, then length-framed elements. Fixed-width counters declare their units and record edition. Each family has its own schema version and tag registry. Unsupported versions or extra required fields fail before effect. Codec tag values and physical key namespace assignments require review before implementation. Raw report bytes belong in scoped immutable storage. Persist only authorized references and redacted metadata in projected records.

## Checkpoints and concurrent claims

Commit attempt identity, authority epoch, fence and reservation before dispatch. Use the original intent to reconcile Terminal after interruption. Append newer evidence snapshots without editing previous ones. An exact receipt replay is idempotent and conflicting current evidence blocks the affected observation. Persist one charge per retry intent. A competing claim must re-read current predecessor settlement and remaining budget.

Treat suite and reporting indexes as rebuildable projections of verified authoritative records. A view uses one immutable cutoff and canonical traversal order. The continuation binds that view and current read scope. A partial view or stale cursor supplies no new passing result.

## Compatibility and review

Preserve attempt identity, retry charges and immutable report digests across migrations. Keep cohort and parser editions for historical comparison. Restore metadata with its referenced objects, block missing or corrupt references, and preserve a verified prior generation for rollback. A newly readable legacy record needs actual applicable evidence before producing current qualification.

Exercise [EXECUTION-T02](modules/execution.md), [RESULTS-T01](modules/results.md), [FLAKY-DETECTION-T02](modules/flaky_detection.md) and [REPORTING-T01](modules/reporting.md) around commits, lost responses and restore. Schema byte vectors, index rebuild tests, retention policy and independent review remain pending.
