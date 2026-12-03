# Danga build adapter

**ZIP-COMPILATION-ADAPTERS-DANGA-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/danga.rs`

## Boundary and inputs

Accept a pinned, enrolled Danga adapter and a qualified Zamani toolchain negotiation result. Match the supported adapter edition, target and lock policy explicitly. Record identity and protocol observations without assuming supported behavior from a program name or version text.

## Behavior and failure handling

If any required capability is unqualified, return unavailable before spawn. Use only structured arguments in the approved build environment. Preserve actual output manifest, toolchain provenance and verified completion. No version fallback or implicit installation is allowed.

## Negotiated Danga binding

Use a versioned enrollment record that names exact Danga and Zamani toolchain identities, supported command schema, target capabilities, lock handling and output evidence format. Match each required capability explicitly and distinguish a missing response from a qualified unsupported response.

Translate a reviewed semantic build request into structured arguments only after capability resolution. Return scoped stage and manifest references with their format edition. A protocol change invalidates the previous binding until the adapter qualifies it again.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for versioned adapter negotiation and output evidence fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-DANGA-T01.** Provide a discovered executable with no qualifying toolchain capability and verify zero starts. Select a qualified synthetic adapter and verify its exact version enters the build identity.

**ZIP-COMPILATION-ADAPTERS-DANGA-T02.** Change the output evidence format alone in a synthetic negotiation. Verify the previous stage decoder cannot qualify the result.
