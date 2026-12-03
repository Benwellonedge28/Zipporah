# Compilation platform qualification

**ZIP-COMPILATION-PLATFORM-001 · v1.0 · Owner:** Compilation maintainers. **Maturity:** D4 candidate. Proposed qualification plan.

A build capability applies to an exact enrolled adapter, toolchain component set, host execution profile, output target and ABI, evidence format, and approved containment profile. A change to any required binding calls for fresh evidence or a reviewed compatibility rule. Apply the [platform capability standard](../../../PORTABILITY_STANDARD.md) and use the [conformance plan](cross-module-conformance.md) for the shared pipeline.

## Qualification record

Record the candidate revision, fixture identity, adapter edition, component digests, host, target, output rule, filesystem behavior, Terminal and Resources receipt bindings, probe timestamps and qualified evidence references. Compare the complete target and feature combination. Store one result per reviewed binding. A detected installation is only inventory. Qualification is Supported, Unsupported, Unavailable or Expired under the current policy.

| Required probe | Evidence and denial |
| --- | --- |
| Enrolled executable and component set | Actual resolved executable and all required compiler, linker and support digests match. Same displayed version with changed bytes blocks the old resolution. |
| Local dependency input and network policy | Confirm required locked artifacts qualify and capture scope of denied egress in a harmless local fixture. Missing input is Unavailable without implicit acquisition. |
| Root and output identity | Attest canonical path behavior, case sensitivity, alias handling and immutable publication under the approved filesystem. Unsafe or unresolved path identity blocks the profile. |
| Supervision and bounded output | Record actual group exit and teardown, tested cancellation behavior and explicit incomplete diagnostics when the output budget is exhausted. |
| Cross-target and artifact attribution | Prove host-to-target capability, then separately verify the actual output's type and target metadata. A host artifact cannot satisfy the cross-target result. |

## Adapter-specific evidence

Use [adapter selection](modules/adapters/mod.md) for exact edition resolution. Cargo, Go, Maven and npm add workspace or project selection and locked input proof. CMake adds the configure-to-build receipt and generated metadata scope. Gradle adds distribution and worker settlement proof. Make adds the included-input digest closure. Python adds interpreter, backend and hook edition. Danga adds its negotiated build and output capability format. Generic execution requires the exact reviewed recipe and declared artifacts. Run the linked source-file fixtures for each advertised adapter combination.

Publish support only after the mandatory probes and case evidence qualify on the exact host and target scope. Document unsupported features explicitly. Record actual command parameters, policy, toolchain, outcome and fixture digests. No host, target or adapter combination is declared qualified by this design.
