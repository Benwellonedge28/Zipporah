# Source analysis boundary

**ZIP-SOURCE-ANALYSIS-LIB-001 · v1.1 · Owner:** Source-analysis maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/source-analysis/src/lib.rs`

## Boundary and inputs

Expose the validated Repository snapshot input, scoped parse observations, graph queries and index-generation commands. The [crate design](../../DESIGN.md) describes candidate call shapes. Keep checked constructors and staged-generation handles crate-private. Observations borrow no adapter-native state once returned.

## Behavior and failure handling

Inject enrolled read, parser and index ports via composition. First-party edges remain Foundation and Repository. Construction performs no I/O. Missing composition disables only the affected operation. Publication goes through the revision-checked index owner. The facade owns no persistence schema.

## Acceptance

**ZIP-SOURCE-ANALYSIS-LIB-T01.** Construct the facade with synthetic ports and count zero calls before an explicit request. Verify an incomplete parse cannot be passed to an unchecked publication constructor.
