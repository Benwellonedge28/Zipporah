# Scoped proposed repair

**ZIP-DEBUGGING-REPAIR-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/repair.rs`

## Boundary and inputs

Propose an immutable candidate patch for a scoped, reproduced application failure. Bind baseline, failure evidence, approved paths and exact preimages, planned verification and residual uncertainty. Preserve patch bytes and its digest independent of any suggestion text.

## Behavior and failure handling

Send the proposal through the owning engineering and verification flows. The role does not silently write, commit or publish. A change outside allowed paths or based on incompatible preimage blocks review. A model statement of success cannot alter accepted outcomes.

## Proposal and validation handoff

For an ordinary synthetic application failure, pin the baseline tree, qualified failure evidence, authorized edit scope and exact preimages. Keep the immutable proposed patch reference, intended behavior and verification plan together with the cause uncertainty recorded in [root cause assessment](root_cause.md).

Return proposal, incompatible preimage or out-of-scope result. The owning engineering change flow independently verifies the full edit scope and authority. [Validation](validation.md) can qualify only the candidate actually reviewed and exercised. A baseline change requires fresh proposal review.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for preimage validation and engineering handoff fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-REPAIR-T01` | Propose a change to one approved synthetic fixture file and one path outside the reviewed edit set. Separately submit a success statement with no evidence. | Report out-of-scope proposal and unqualified claim. The owning repository sees zero writes. |
| `ZIP-DEBUGGING-REPAIR-T02` | Seal a proposal for an approved file, then change that file's preimage in the synthetic baseline snapshot. | The original proposal becomes stale even though the path is still allowed. Require a fresh reviewed binding. |

## Acceptance

**ZIP-DEBUGGING-REPAIR-T01.** Submit an otherwise fitting synthetic patch touching one unapproved file, then provide a model claim of repair with no evidence. Both remain unaccepted and no repository mutation is triggered.

**ZIP-DEBUGGING-REPAIR-T02.** Update an approved file after proposal sealing and verify the original patch becomes stale even when the path remains within authorized scope.
