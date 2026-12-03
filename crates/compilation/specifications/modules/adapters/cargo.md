# Cargo build adapter

**ZIP-COMPILATION-ADAPTERS-CARGO-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/cargo.rs`

## Boundary and inputs

Bind qualified Cargo and compiler identities, pinned repository tree, package selection, target, feature set, build profile and locked dependency digest. Normalize structured requests against the enrolled adapter edition. Account for compilation and project-defined build steps under the same containment and resource authority.

## Behavior and failure handling

Verify that the resolved graph matches the approved lock before launch. Use the observed local approved dependency set. Missing dependencies produce a typed failure unless a separately reviewed fetch is allowed. Verify lock and required outputs again before sealing.

## Cargo workspace and receipts

Resolve package selectors to stable member identities from the pinned workspace. Pin feature selections per member and verify the requested target and profile against the enrolled toolchain proof. Record Cargo edition, compiler identity, lock digest and local dependency manifest in the stage binding. Treat build scripts and procedural macros as project workload under the same admitted containment.

Normalize diagnostic and artifact observations by the adapter's structured output edition. A successful Cargo exit with no complete required artifact observation leaves artifact qualification blocked. Check project and lock digests before sealing. An interrupted launch returns to the owning intent for reconciliation.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for workspace selection, lock validation and structured output fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-CARGO-T01.** Change the locked graph after planning and offer an unavailable local dependency. Verify both cases yield zero unapproved network calls and cannot create a successful artifact receipt.

**ZIP-COMPILATION-ADAPTERS-CARGO-T02.** Request one of two members with similar display names and submit an artifact from the other member. Verify its receipt cannot qualify the selected member.
