# Approved dependency materialization

**ZIP-COMPILATION-DEPENDENCY-RESOLUTION-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/dependency_resolution.rs`

## Boundary and inputs

Resolve the approved immutable lock and artifact manifest against pinned local approved sources. Compare exact versions, source identities and checksums. Partition resolved inputs, missing items and integrity conflicts. Dependency discovery supplies neither install authority nor network consent.

## Behavior and failure handling

Offline leaves missing entries unresolved without egress. A separately authorized fetch must prove current exact source, destination, integrity and budget before promoting artifact data. Unknown response retains its original intent. Do not change the lock or select alternative dependencies to satisfy the plan.

## Acceptance

**ZIP-COMPILATION-DEPENDENCY-RESOLUTION-T01.** Remove one cached dependency and alter a second one's checksum. Report missing and integrity conflict separately. No network or lock mutation occurs under local-only policy.
