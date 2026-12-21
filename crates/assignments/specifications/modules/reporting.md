# Read-only reporting and audit

**ZIP-ASSIGNMENTS-REPORTING-001 · v1.1 · Owner:** Assignments maintainers. **Maturity:** D4 candidate for the typed decision only.

**Planned source:** `crates/assignments/src/reporting.rs`

## Required implementation behavior

Read a scope-filtered consistent snapshot and summarize status, task progress, verification and unresolved effects. Never fetch private payloads to format status. Histories are cursor-bound.

## Interface and responsibility

The reporting port authenticates and obtains the current read grant before accessing the aggregate. Supply the resulting typed workspace and an already scope-filtered `View<'a>`. The view owns one assignment ID, one [snapshot](progress.md), unmet mandatory gate count and unresolved effect count. No source blobs or private payload fields enter this type. Call `report(authorized: Identifier, view: &View<'_>, resume: Option<&Cursor>) -> Result<Summary, AssignmentError>`.

Check the workspace kind and exact identity first. Denial returns ScopeDenied without disclosing status or cursor. Match every supplied cursor field against workspace, assignment, plan and revision before projecting. Drift gives RevisionConflict. Use the pinned projection with the two counts and cursor as the immutable Summary. A caller must restart pagination after drift. The history adapter separately authenticates any serialized cursor and binds the page position. A cursor cannot grant access. Sorting and redaction at the presentation layer never trigger a write or automatic refresh.

## Acceptance

The [executable reference](../../../../contracts/acceptance/assignments/boundaries.rs) defines the exact borrowed fields and types for this example. Run `boundaries::tests::rendering` through the [Foundation harness](../../../../contracts/acceptance/foundation/check.sh). The test exercises the local decision. Verify external adapters separately.

**ZIP-ASSIGNMENTS-REPORTING-T01.** Unauthorized workspace shows no summary or cursor; duplicate rendering is side-effect free.

Independent review must verify the preconditions and calling ports. Qualification of the complete service remains open.
