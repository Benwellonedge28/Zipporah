# Rebuild qualification

**ZIP-COMPILATION-REPRODUCIBILITY-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/reproducibility.rs`

## Boundary and inputs

Define a bounded comparison between exact reviewed source, dependency graph, toolchain, environment, target and output manifest. Pin comparison mode and any approved normalization before running independent attempts. Carry actual provenance for both candidate and comparison observations.

## Behavior and failure handling

Accept exact reproducibility only when required output digests match under qualified equivalent inputs. An approved normalized comparison records its narrower claim and transformation evidence. Missing or mismatched environment prevents direct conclusions. A successful single build or cache hit does not prove independent reproduction.

## Acceptance

**ZIP-COMPILATION-REPRODUCIBILITY-T01.** Compare two controlled builds with identical bindings, then change SDK or target. The changed input is a different scope even if file names or digests happen to match.
