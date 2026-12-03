# Python build adapter

**ZIP-COMPILATION-ADAPTERS-PYTHON-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/python.rs`

## Boundary and inputs

Pin interpreter, qualified build backend, locked inputs, project snapshot and target package requirements. Bind each build hook to the reviewed contained invocation. Distinguish toolchain setup and package build receipts.

## Behavior and failure handling

Report missing backend or locked input as unavailable without global install or fetching. Any independently approved dependency acquisition uses the scoped artifact policy. Qualify produced package bytes and declared manifest against actual successful completion before returning references.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-PYTHON-T01.** Remove the enrolled backend and assert zero installation and build calls. Then produce a synthetic package with a different artifact digest and verify qualification fails.
