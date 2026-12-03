# Compilation durable records

**ZIP-COMPILATION-RECORDS-001 · v1.0 · Owner:** Compilation maintainers. **Maturity:** D4 candidate. Proposed record schemas.

This design assigns keys, writers and recoverable checkpoints to the [implementation interfaces](implementation-interfaces.md). The composed storage adapter owns physical storage and atomic domain transactions. Apply the [persistence](../../../PERSISTENCE_STANDARD.md) and [compatibility](../../../COMPATIBILITY_STANDARD.md) standards.

## Authoritative records

| Family and key components | Required payload in field order | Writer and condition |
| --- | --- | --- |
| Build plan by workspace and plan digest | candidate tree, plan binding reference, format edition | Build publishes after exact input validation. Immutable. |
| Stage intent by workspace, attempt and stage ordinal | plan digest, request digest, authority reference, worker fence, reservation reference, stage disposition, optional Terminal receipt reference | Build journals intent before dispatch. Updates require expected revision. Terminal attests process facts. |
| Manifest by workspace and manifest digest | attempt, plan digest, artifact rule digest, immutable entry-list reference, verified stage evidence reference | Artifacts publishes after immutable bytes are verified. Immutable. |
| Build verdict by workspace, attempt and evidence snapshot digest | plan digest, optional manifest digest, disposition, ordered reason references, settlement references | Build verification issues a scoped outcome. Immutable. |
| Cache entry by protection scope and canonical cache key | state, manifest reference, accepted build receipt, promotion intent reference, ordered conflict references | The cache owner mutates under expected revision. Readers recheck revision before returning a hit. |

Ordinal is zero-based in the ordered plan. Use unsigned 64-bit big-endian lengths and counts, fixed-width numeric scalars defined by the owning type, canonical Foundation digests, and length-prefixed canonical identity bytes supplied by the identity owner. Encode required values in the listed order. Options use one presence byte, then the field when present. Sequences carry a count followed by elements in their defined order. Enum tags are assigned per record edition before the codec is approved. Each record carries a separate family and schema edition. Reject unknown required fields, repeated keys and trailing input at that edition. The existing [cache key framing](modules/cache.md) remains its own format. Artifact bytes and sensitive launch values stay outside the journal.

## Transactions and recovery

Commit the stage intent and fence together. Dispatch through Terminal after that commit. Commit later observations against the original identity and expected revision. Publish immutable artifact objects before committing a verified manifest reference. A committed reference with absent or mismatched bytes blocks its consumers as corruption. A temporary object without a committed reference remains owned by staging until authority and retention permit cleanup.

On restart fence stale workers, read the highest contiguous stage checkpoint and reconcile outstanding intents. Recover qualified publication separately from build execution. An uncertain promotion never restarts the compiler. Cache collision stores both receipts before quarantining the entry. Release staged resources only after the owning operation settles.

## Compatibility and review

Back up referenced immutable objects and their authoritative records together. Rebuild lookup projections from the verified generation. Migrate by codec family and stable logical key, keeping the prior generation readable through cutover and rollback. Preserve recorded digests and canonical cache key editions. A migration cannot establish a missing receipt or renew a grant.

Review byte vectors, tag assignments, kill points and restore against [BUILD-T01](modules/build.md), [ARTIFACTS-T01](modules/artifacts.md) and [CACHE-T01](modules/cache.md). Compiled codecs, concrete retention schedules and measured storage behavior remain pending.
