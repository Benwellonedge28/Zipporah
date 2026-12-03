# Python build adapter

**ZIP-COMPILATION-ADAPTERS-PYTHON-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/python.rs`

## Boundary and inputs

Pin interpreter, qualified build backend, locked inputs, project snapshot and target package requirements. Bind each build hook to the reviewed contained invocation. Distinguish toolchain setup and package build receipts.

## Behavior and failure handling

Report missing backend or locked input as unavailable without global install or fetching. Any independently approved dependency acquisition uses the scoped artifact policy. Qualify produced package bytes and declared manifest against actual successful completion before returning references.

## Backend hooks and package identity

Select the interpreter, backend and approved hooks using the pinned project declaration and local build inputs. Record target and declared package kind alongside each hook stage. The owned build environment is separate from the host interpreter state.

Verify the exact package manifest reference and digest against the declared package kind after the mandatory hooks settle. Missing backend evidence or an unsupported hook blocks before invocation. A partially generated package remains outside the accepted artifact set.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for backend selection, hook receipts and package manifest fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-PYTHON-T01.** Remove the enrolled backend and assert zero installation and build calls. Then produce a synthetic package with a different artifact digest and verify qualification fails.

**ZIP-COMPILATION-ADAPTERS-PYTHON-T02.** Offer a qualified interpreter with a hook receipt from a different backend edition. Verify the package gate remains blocked.
