# Maven build adapter

**ZIP-COMPILATION-ADAPTERS-MAVEN-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/maven.rs`

## Boundary and inputs

Pin enrolled Maven and JVM identities, immutable project and dependency inputs, exact lifecycle goal list and scoped local dependency store. Approved remote repositories are separate egress bindings. Keep configuration provenance tied to the artifact plan.

## Behavior and failure handling

If the local store lacks a required dependency, report unavailable and stop unless the reviewed fetch boundary independently permits retrieval. Keep project plugin execution contained. Verify actual stage outcome and exact expected artifacts before accepting build evidence.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MAVEN-T01.** Remove a required synthetic dependency under offline policy. Verify the missing input is reported distinctly and no repository call or artifact promotion occurs.
