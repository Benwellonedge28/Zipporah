# Artifact integrity and scope

**ZIP-COMPILATION-ARTIFACTS-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/artifacts.rs`

## Boundary and inputs

Define an immutable artifact entry with normalized scoped output identity, digest, length, mode, target and toolchain provenance. Expected output rules identify required entries and permitted extra classes. Collect only from the pinned staging root under an admitted scan.

## Behavior and failure handling

Verify complete bytes and stable identities before creating immutable references. Deny missing required entries, unsupported object types and unauthorized extras. A valid file can be retained as provisional evidence after a failed build, but cannot count as accepted output. Promotion also requires a verified stage and cleanup disposition.

## Manifest inputs and validation

Each artifact entry carries an approved root-relative output path, exact byte length, tagged content digest, declared output class and mode, candidate/tree binding, target and verified stage receipt reference. Use the repository’s normalized scoped path comparison rules. Sort by canonical path key and reject collisions, duplicate entries and unauthorized additions.

Open only regular files through qualified scoped handles. File names and stage timestamps establish no provenance. Compare observed identity and length across the admitted read, verify bytes using the qualified digest adapter, and obtain the immutable object receipt before referencing it. Record rejected or missing entries as scoped observations. Stage residue from another attempt cannot qualify even when it matches the expected name.

Only the owning build can seal a verified manifest, after every mandatory output matches its rule and the corresponding successful, settled stage. Uncertain durability retains the previous authoritative manifest. Never clean an unresolved or still referenced object on the basis of a failed promotion.

## Acceptance

**ZIP-COMPILATION-ARTIFACTS-T01.** Produce expected file names with one missing member, altered content or stale prior-run data. Verify none supplies a complete accepted manifest. A qualified receipt names exact immutable bytes.
