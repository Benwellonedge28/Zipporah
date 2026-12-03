# Cargo build adapter

**ZIP-COMPILATION-ADAPTERS-CARGO-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/cargo.rs`

## Boundary and inputs

Bind qualified Cargo and compiler identities, pinned repository tree, package selection, target, feature set, build profile and locked dependency digest. Normalize structured requests against the enrolled adapter edition. Account for compilation and project-defined build steps under the same containment and resource authority.

## Behavior and failure handling

Verify that the resolved graph matches the approved lock before launch. Use the observed local approved dependency set. Missing dependencies produce a typed failure unless a separately reviewed fetch is allowed. Verify lock and required outputs again before sealing.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-CARGO-T01.** Change the locked graph after planning and offer an unavailable local dependency. Verify both cases yield zero unapproved network calls and cannot create a successful artifact receipt.
