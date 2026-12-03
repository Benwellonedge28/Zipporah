# Evidence-bound change impact

**ZIP-SOURCE-ANALYSIS-IMPACT-ANALYSIS-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/impact_analysis.rs`

## Boundary and inputs

Compare two authorized generations with matching analysis profile and compatible evidence. Seed from changed paths and changed definition bindings. Traverse reverse dependencies using canonical queue order, preserving path, observed dependency kind and the generation that supplied it.

## Behavior and failure handling

Return observed and inferred impact separately, with unresolved frontier, scope gaps and budget termination. Include removals using the old generation and new references using the new generation. Claim no impact within declared scope only when comparison and traversal coverage are complete. Scope changes may require a rebuild.

## Acceptance

**ZIP-SOURCE-ANALYSIS-IMPACT-ANALYSIS-T01.** Remove a declaration with a known consumer and introduce an unresolved reference. Report the known consumer and unknown frontier; budget exhaustion must leave the result incomplete.
