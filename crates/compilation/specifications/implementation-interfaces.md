# Compilation implementation interfaces

**ZIP-COMPILATION-INTERFACES-001 · v1.0 · Owner:** Compilation maintainers. **Maturity:** D4 candidate. Planned Rust interfaces.

This design defines the typed handoffs among plan preparation, supervised execution, artifact verification and cache admission. The [crate design](../DESIGN.md) and linked source-file contracts govern their implementation. Existing first-party edges supply Repository snapshot resolution, Terminal supervision, Resources admission and Foundation values. The composition root supplies persistence and enrollment ports.

## Interface and type ownership

The signatures below are Rust-shaped pseudocode. Each module name is relative to the Compilation crate. Requests passed by value transfer ownership into the operation. Borrowed views are read only for the call. Adapter result DTOs are unchecked until bound to owning evidence. Digests use the canonical [Foundation Digest](../../foundation/specifications/modules/types/digest.md).

| Planned source | Operation and result | Validation and effects |
| --- | --- | --- |
| [build.rs](modules/build.md) | `prepare(request: build::BuildRequest) -> Result<build::BuildPlan, error::CompilationError>` | Resolve the pinned snapshot, target, adapter, component set, environment, lock and artifact rules. Return a read-only plan. |
| [compiler.rs](modules/compiler.md) | `dispatch(request: compiler::StageRequest, cancel: CancellationToken) -> Result<compiler::StageObservation, error::CompilationError>` | Hand the original stage intent and structured request to Terminal. The journal commits the intent before a process can start. |
| [artifacts.rs](modules/artifacts.md) | `seal(input: artifacts::ManifestInput, cancel: CancellationToken) -> Result<artifacts::VerifiedManifest, error::CompilationError>` | Validate current stage and immutable storage receipts. Return a manifest with exact producing scope. |
| [verification.rs](modules/verification.md) | `qualify(input: &verification::EvidenceSnapshot) -> verification::BuildQualification` | Reduce verified observations deterministically. Only Accepted can provide a qualified build receipt to cache admission. |
| [cache.rs](modules/cache.md) | `promote(request: cache::PromotionRequest, cancel: CancellationToken) -> Result<cache::PromotionOutcome, error::CompilationError>` | Recheck authority, scope, original intent and entry revision before committing or quarantining the record. |

`CancellationToken` refers to the [Foundation cancellation interface](../../foundation/specifications/modules/cancellation.md). The adapter contract must use the [Rust interface standard](../../../API_STANDARD.md) for object-safe async implementations, including budget charging before allocation and the effect of a dropped future.

## Required record shape

| Type | Required data | Construction authority |
| --- | --- | --- |
| `build::BuildRequest` | Repository and candidate tree, target and profile selector, approved stage declaration, authority reference and resolved budget context | Caller submits an unqualified request |
| `build::BuildPlan` | Request binding, immutable plan digest, qualified target, toolchain and adapter editions, locked inputs, environment, ordered stages and artifact rules | Plan builder seals after validation |
| `compiler::StageRequest` | Attempt and stage intent, approved executable, ordered argument tokens, rooted working scope, environment binding and resource receipt | Build journal binds the exact request before dispatch |
| `compiler::StageObservation` | Attempt and stage binding, process disposition, diagnostic and output references, settlement and owning receipt references | Dispatcher admits actual Terminal observations |
| `artifacts::ManifestInput` and `artifacts::VerifiedManifest` | Input carries candidate, scope, artifact rules, completed stage receipts and object references. Verified output retains immutable manifest digest and entry evidence. | Only artifact verification issues the verified type |
| `verification::EvidenceSnapshot` and `verification::BuildQualification` | Input binds plan, attempt, qualified stage evidence, manifest evidence and cutoff. Output is Accepted, Failed or Blocked, with typed reasons and cleanup obligations. | Qualification issues the verdict for the sealed snapshot |
| `cache::PromotionRequest` and `cache::PromotionOutcome` | Request binds namespace, canonical key, expected revision, grant, verified manifest and accepted receipt. Outcome records committed, conflicting, blocked or unresolved disposition. | Cache owns promotion and reconciliation receipts |

Use explicit units for byte counts and monotonic deadline comparisons. The live admission policy owns time and resource bounds. Persist scope, version, receipts and validated values. Store opaque provider references under their scope. The [environment contract](modules/environment.md) governs sensitive values and cache eligibility. First-party implementation uses Safe Rust.

## Sequencing and misuse checks

Prepare the plan before admitting a stage. A changed SDK, target or lock requires fresh qualification. If dispatch acknowledgement is unavailable, reconcile the original stage before permitting dependent work. A verified failure remains visible while cleanup is outstanding. Qualification performs a pure reduction over a sealed evidence snapshot. Promotion is a distinct effect with a separate identity.

Compile a downstream plan-reader and probes that attempt to construct a verified manifest and promote a foreign or unqualified receipt. Use [cross-module conformance](cross-module-conformance.md) for lifecycle evidence. Full type definitions, native adapter behavior and independent review are pending.
