# Gradle build adapter

**ZIP-COMPILATION-ADAPTERS-GRADLE-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/gradle.rs`

## Boundary and inputs

Bind approved distribution and wrapper identity, JVM, immutable dependency inputs, requested tasks, target and relevant build settings. A wrapper file found in the repository is input data. Obtain a qualified invocation from the enrolled adapter instead of inheriting execution authority.

## Behavior and failure handling

Disallow implicit downloads. Permit a reused worker only when the adapter proves workload isolation, exact environment compatibility, ownership and cleanup under policy. Treat project task code as contained workload. Publish only verified outputs from the current stage.

## Distribution and worker identity

Pin the distribution and JVM artifacts, project settings, declared tasks and dependency inventory. Bind the selected worker identity, exact environment and ownership to the attempt. Treat wrapper metadata as project input and validate it against the enrolled distribution record.

Reuse a worker only with current compatible isolation and verified prior settlement. Worker eligibility is independent of Gradle exit status and required output completeness. When reuse is denied, new dispatch still requires fresh admission and the same pinned toolchain inputs.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for distribution binding, worker admission and task receipt fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic adapters and scoped local data for these cases. Capture the planned binding, owning receipt or verified absence, and cleanup disposition for each operation. Any qualified evidence must name the exact fixture and candidate used.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-GRADLE-T01` | Remove the pinned distribution from a synthetic store, then offer a reusable worker with the wrong environment digest under a complete input set. | Record distribution unavailable with zero downloads. The mismatched worker receives zero tasks. |
| `ZIP-COMPILATION-ADAPTERS-GRADLE-T02` | Keep worker identity and environment compatible but hold its prior workload's cleanup obligation open. | Return worker ineligible and zero new tasks to that worker. Preserve the owning settlement reference. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-GRADLE-T01.** Provide a missing pinned distribution and observe a typed dependency failure with zero network calls. Offer a worker with a mismatched environment and confirm it is not reused.

**ZIP-COMPILATION-ADAPTERS-GRADLE-T02.** Provide an otherwise compatible worker whose prior scope is unsettled. Verify it receives zero new work.
