# Target capability validation

**ZIP-COMPILATION-TARGET-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/target.rs`

## Boundary and inputs

Represent normalized target identity, ABI, enabled features and required output kinds. Match target support against exact qualified toolchain and backend editions. Keep host and intended target distinct. Unknown ABI or incompatible feature requirements deny before dispatch.

## Behavior and failure handling

Changing target invalidates prior plan, resource estimate, evidence applicability and cache key. Do not silently substitute the host platform or drop features. Require a qualified cross-target stage or explicit unsupported result. Record what was actually built rather than inferring target from file names.

## Capability and artifact binding

Normalize the declared target, ABI, required feature set and output kinds using the pinned adapter rules. Sort set-valued features canonically and reject unknown features, incompatible combinations and ambiguous aliases. Preserve host identity separately. Compare requested capabilities against the observed [toolchain](toolchain.md) component set and distinguish supported native, supported cross-target, unsupported and unavailable evidence. Unavailable evidence blocks dispatch pending qualified observations.

Carry the normalized identity and rule edition into [build](build.md) planning and cache identity. Pass the required output profile to [artifacts](artifacts.md). Qualification uses adapter-defined observed artifact metadata or a qualified build receipt as required by the output rule. The host and filename extension alone cannot establish the target of the produced artifact.

## Host, target and output proofs

Bind the target selection to normalized target and ABI, enabled feature set, output class, rule edition, exact toolchain and the qualified host execution profile. Qualification compares the requested feature and ABI combination as a whole. Support for each feature separately does not establish support for their combination. A cross-target proof must match both the supported host/toolchain combination and intended output target.

A changed request, host profile or capability scope requires new admission evidence before dispatch. A build plan's target proof establishes capability to produce the requested kind, while artifact qualification reads metadata or other review-approved evidence for the actual output. Missing output metadata or an observed target mismatch stays visible as separate evidence.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for canonical target rules and observed artifact metadata for supported targets and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-TARGET-T01` | Change only the target of an accepted synthetic plan, then request an unsupported ABI. | Recalculate admission and derive a different cache identity. The unsupported request has zero launches. |
| `ZIP-COMPILATION-TARGET-T02` | Use a qualified cross-target plan and provide a staged artifact with host ABI metadata. | Preserve qualified capability to launch, while rejecting actual output qualification. |

## Acceptance

**ZIP-COMPILATION-TARGET-T01.** Change the target in a previously accepted plan. Verify recalculated admission and a different cache identity. Submit unsupported ABI and confirm no launch.

**ZIP-COMPILATION-TARGET-T02.** Provide a qualified cross-target plan with an artifact carrying host ABI metadata. Verify the original plan is supported and the artifact still fails target qualification.
