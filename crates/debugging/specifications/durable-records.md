# Debugging durable records

**ZIP-DEBUGGING-RECORDS-001 · v1.0 · Owner:** Debugging maintainers. **Maturity:** D4 candidate. Proposed record schemas.

This design persists evidence and ownership for approved local synthetic application sessions. Use the [implementation interfaces](implementation-interfaces.md) with the [persistence standard](../../../PERSISTENCE_STANDARD.md) and [compatibility standard](../../../COMPATIBILITY_STANDARD.md). The composed journal owns storage and Terminal owns supervised native effects.

## Authoritative records

| Family and key components | Required payload in field order | Writer and condition |
| --- | --- | --- |
| Session by workspace and session ID | candidate tree, binary and adapter binding, fixture reference, authority and policy references, durable charge count, fence state | Session updates through expected revision |
| Attempt by session and attempt ID | original intent, charged slot, request binding, supervisor scope, last qualified disposition, ordered pending obligations | Session commits intent and charge together before launch |
| Observation by session, attempt and evidence digest | adapter or decoder edition, stopped event or other source binding, qualification and redaction states, authorized object reference | Diagnostic or observation owner appends verified scoped evidence |
| Assessment by hypothesis revision and comparison digest | candidate binding, predicate and alternative references, evidence cutoff, typed result, ordered observation references | Cause assessor seals its scoped projection |
| Repair proposal by baseline and patch digest | exact preimages, review scope reference, candidate evidence and planned verification references | Repair proposal owner seals immutable bytes for separate engineering review |

Use canonical identity bytes and digests from owning contracts. Frame variable-width fields with unsigned 64-bit big-endian byte lengths. Counts and sequence positions use unsigned 64-bit big-endian integers. Optional reference fields declare a one-byte presence flag. Each family uses its own version and enum tag registry. Decode under admitted size bounds, rejecting unsupported edition and invalid fields before mutation. Tag numbers and physical namespaces are review items. Keep native handles and raw sensitive observations outside these records. Persist authorized redacted references and explicit withheld or unavailable states.

## Recovery and retention

On expiry or revocation commit the fence before admitting more work. On restart restore charge and scope from the verified checkpoint and obtain fresh time and authority. Record a recovered completion only through the original supervisor receipt and retain cleanup obligations until proven settled. Historical stopped-event observations cannot reopen control or variable inspection.

Keep redacted evidence and its authorized immutable object references within the same backup generation. Restore against the same record identities, verify referenced bytes and fence prior workers. Unknown prior evidence remains unresolved and corrupt references block affected conclusions. Rebuild report projections from pinned authorized evidence after migration. Preserve the prior verified generation for rollback and retain decoder and policy edition in every restored observation.

## Review evidence

Use [SESSION-T01](modules/session.md), [DIAGNOSTIC-T02](modules/diagnostic.md), [REPORTING-T02](modules/reporting.md) and [VALIDATION-T01](modules/validation.md) to verify budget retention, redaction and evidence limits before and after restore. Compiled codecs, native settlement and storage behavior, retention windows and independent review remain pending.
