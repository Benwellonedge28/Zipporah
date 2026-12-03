# Explicit generic build adapter

**ZIP-COMPILATION-ADAPTERS-GENERIC-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/generic.rs`

## Boundary and inputs

Accept the enrolled executable, typed arguments, declared inputs and required artifacts from reviewed configuration. Bind exact command digest and allowed environment. Reject an inferred recipe or command string taken from repository text.

## Behavior and failure handling

Run only through qualified Terminal containment. Verify each declared output and actual successful stage before sealing. A plan with absent artifact expectations must be rejected for artifact-producing builds. No default shell, downloaded tool or new credential path is inferred.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GENERIC-T01.** Submit valid synthetic arguments but omit required artifacts. Verify the plan is incomplete. Run an approved fixture with a wrong output and verify no cache promotion.
