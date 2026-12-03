# Python build adapter

**ZIP-COMPILATION-ADAPTERS-PYTHON-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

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

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-PYTHON-T01` | Pin interpreter `I1` and backend `B1`. Remove `B1` for the first run. Restore it and observe package bytes with a different digest in a second run. | First run shows zero builds and installations. Second run records package integrity failure and an unpublished output. |
| `ZIP-COMPILATION-ADAPTERS-PYTHON-T02` | With `I1` and `B1` pinned, submit a settled hook receipt for backend `B2`. | Keep the package gate blocked, retaining the foreign receipt's backend identity. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-PYTHON-T01.** Remove the enrolled backend and assert zero installation and build calls. Then produce a synthetic package with a different artifact digest and verify qualification fails.

**ZIP-COMPILATION-ADAPTERS-PYTHON-T02.** Offer a qualified interpreter with a hook receipt from a different backend edition. Verify the package gate remains blocked.
