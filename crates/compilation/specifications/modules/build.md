# Immutable build execution

**ZIP-COMPILATION-BUILD-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/build.rs`

## Boundary and inputs

Prepare BuildPlan from normalized pinned source, target, adapter and toolchain, required artifact set, structured stages, resolved dependency and environment digests, ownership and finite budgets. Identify the invocation before staging. Run only under the approved supervision and root scope.

## Behavior and failure handling

Persist the stage intent before dispatch. Execute stages in declared order, and stop when any mandatory prerequisite fails or is unknown. Keep diagnostics separate from exit and cleanup. Seal a cacheable result only after successful mandatory stages, verified artifacts and required settlement. Preserve prior observations after interrupted promotion.

## Acceptance

**ZIP-COMPILATION-BUILD-T01.** Fail a mandatory compile stage while an expected artifact exists in stage. Verify no accepted result. Lose a publication reply after a complete build and resolve the original intent without a duplicate execution.
