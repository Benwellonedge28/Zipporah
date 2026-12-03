# Scoped proposed repair

**ZIP-DEBUGGING-REPAIR-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/repair.rs`

## Boundary and inputs

Propose an immutable candidate patch for a scoped, reproduced application failure. Bind baseline, failure evidence, approved paths and exact preimages, planned verification and residual uncertainty. Preserve patch bytes and its digest independent of any suggestion text.

## Behavior and failure handling

Send the proposal through the owning engineering and verification flows. The role does not silently write, commit or publish. A change outside allowed paths or based on incompatible preimage blocks review. A model statement of success cannot alter accepted outcomes.

## Acceptance

**ZIP-DEBUGGING-REPAIR-T01.** Submit an otherwise fitting synthetic patch touching one unapproved file, then provide a model claim of repair with no evidence. Both remain unaccepted and no repository mutation is triggered.
