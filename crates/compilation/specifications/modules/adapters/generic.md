# Explicit generic build adapter

**ZIP-COMPILATION-ADAPTERS-GENERIC-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/generic.rs`

## Boundary and inputs

Accept the enrolled executable, typed arguments, declared inputs and required artifacts from reviewed configuration. Bind exact command digest and allowed environment. Reject an inferred recipe or command string taken from repository text.

## Behavior and failure handling

Run only through qualified Terminal containment. Verify each declared output and actual successful stage before sealing. A plan with absent artifact expectations must be rejected for artifact-producing builds. No default shell, downloaded tool or new credential path is inferred.

## Explicit recipe admission

The reviewed recipe binds a declared executable, structured argument tokens, allowed roots, environment and artifact rule set. Canonicalize the recipe and pin its digest. Validate any input substitution against its declared type and scope before building the launch request.

Each reviewed stage gets its own intent and expected outputs. A missing mandatory output blocks qualification even with a successful terminal receipt. Text or output presented by the command is evidence only. Terminal and the artifact owner enforce dispatch and publication independently.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for recipe schema, launch boundary and output conformance fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GENERIC-T01.** Submit valid synthetic arguments but omit required artifacts. Verify the plan is incomplete. Run an approved fixture with a wrong output and verify no cache promotion.

**ZIP-COMPILATION-ADAPTERS-GENERIC-T02.** Change one structured token after review and verify that the earlier recipe digest cannot authorize launch.
