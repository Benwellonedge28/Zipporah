# Maven build adapter

**ZIP-COMPILATION-ADAPTERS-MAVEN-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/maven.rs`

## Boundary and inputs

Pin enrolled Maven and JVM identities, immutable project and dependency inputs, exact lifecycle goal list and scoped local dependency store. Approved remote repositories are separate egress bindings. Keep configuration provenance tied to the artifact plan.

## Behavior and failure handling

If the local store lacks a required dependency, report unavailable and stop unless the reviewed fetch boundary independently permits retrieval. Keep project plugin execution contained. Verify actual stage outcome and exact expected artifacts before accepting build evidence.

## Project and plugin resolution

Pin selected project modules, effective build profile, ordered goals, enrolled Maven and JVM editions, and approved dependency and plugin evidence. Both normal and plugin artifacts need exact lock or reviewed manifest matches before the associated stage can launch.

Bind the local store to its qualifying approved source and keep workspace staging separate from this input store. Preserve per-stage qualified outputs and actual runner evidence. Failed project or plugin work cannot publish staged artifacts.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for profile and plugin provenance and scoped store fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MAVEN-T01.** Remove a required synthetic dependency under offline policy. Verify the missing input is reported distinctly and no repository call or artifact promotion occurs.

**ZIP-COMPILATION-ADAPTERS-MAVEN-T02.** Remove an approved plugin entry while leaving dependencies present and verify the missing plugin blocks the plan without remote retrieval.
