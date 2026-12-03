# Gradle build adapter

**ZIP-COMPILATION-ADAPTERS-GRADLE-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/gradle.rs`

## Boundary and inputs

Bind approved distribution and wrapper identity, JVM, immutable dependency inputs, requested tasks, target and relevant build settings. A wrapper file found in the repository is input data. Obtain a qualified invocation from the enrolled adapter instead of inheriting execution authority.

## Behavior and failure handling

Disallow implicit downloads. Permit a reused worker only when the adapter proves workload isolation, exact environment compatibility, ownership and cleanup under policy. Treat project task code as contained workload. Publish only verified outputs from the current stage.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GRADLE-T01.** Provide a missing pinned distribution and observe a typed dependency failure with zero network calls. Offer a worker with a mismatched environment and confirm it is not reused.
