# Approved dependency materialization

**ZIP-COMPILATION-DEPENDENCY-RESOLUTION-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/dependency_resolution.rs`

## Boundary and inputs

Resolve the approved immutable lock and artifact manifest against pinned local approved sources. Compare exact versions, source identities and checksums. Partition resolved inputs, missing items and integrity conflicts. Dependency discovery supplies neither install authority nor network consent.

## Behavior and failure handling

Offline leaves missing entries unresolved without egress. A separately authorized fetch must prove current exact source, destination, integrity and budget before promoting artifact data. Unknown response retains its original intent. Do not change the lock or select alternative dependencies to satisfy the plan.

## Resolution and publication

Read the pinned lock into a canonical set of required entries keyed by source identity, package identity and exact locked version. An entry qualifies when approved artifact bytes match the expected digest and the artifact record binds the exact source. Distinguish available, missing, integrity conflict and unsupported metadata. A partial resolution cannot be passed as a complete dependency graph to [build planning](build.md).

For an independently authorized fetch, persist the exact lock entry and destination intent before invoking the approved provider. Recheck authority and remaining resources at acquisition. Verify bytes under the declared digest and publish only the verified object through its owning storage boundary. Keep incomplete data in its owned staging scope. A lost acknowledgement requires intent reconciliation. No implicit replacement or lock rewrite occurs.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for locked identity conformance and publication recovery with local synthetic providers and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-DEPENDENCY-RESOLUTION-T01.** Remove one cached dependency and alter a second one's checksum. Report missing and integrity conflict separately. No network or lock mutation occurs under local-only policy.

**ZIP-COMPILATION-DEPENDENCY-RESOLUTION-T02.** Make a staging publication reply unavailable and replay the same authorized acquisition intent. Verify one qualified artifact record and an unchanged lock. Confirm a matching digest claimed by a different source does not resolve the locked entry.
