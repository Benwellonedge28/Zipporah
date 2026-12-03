# Make build adapter

**ZIP-COMPILATION-ADAPTERS-MAKE-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/make.rs`

## Boundary and inputs

Bind the approved makefile and included inputs, target names, exact toolchain and normalized argument and environment evidence. Resolve only reviewed target actions. Treat recipes as workload code and keep configuration, inputs and resulting receipts scoped to this plan.

## Behavior and failure handling

Run the selected build in qualified containment with bounded processes, write paths and network policy. Recipe output cannot grant new effects. A missing target or unsupported control blocks the build before launch. Success needs actual stage receipts and required output verification.

## Recipes and declared products

Resolve the approved makefile and included file digests, explicit target list, toolchain and allowed output manifest. Bind the actual working root and ordered argument list to the build plan. The adapter classifies the selected recipes as contained workload code.

Recheck included input revisions before dispatch. Partial outputs after recipe failure remain in owned staging and cannot be promoted. The verified result requires process settlement and output attribution to that attempt.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for included-input tracking and recipe outcome attribution and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-MAKE-T01` | Use a local synthetic recipe with an enrolled mock filesystem that rejects a dummy read outside the approved root. | Capture the actual containment decision and failed stage outcome, with no accepted artifact or cache promotion. |
| `ZIP-COMPILATION-ADAPTERS-MAKE-T02` | Pin a main makefile and one included input, then change only the included input before launch. | Block the stale plan and record zero launches under the original included-input binding. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MAKE-T01.** Use a synthetic recipe that requests an unapproved file read and verify denial at containment. Verify the failure is recorded and never supplies a qualified artifact.

**ZIP-COMPILATION-ADAPTERS-MAKE-T02.** Change one included makefile while preserving the top-level digest. Verify the original plan is stale and cannot dispatch.
