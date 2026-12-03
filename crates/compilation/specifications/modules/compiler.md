# Supervised compiler dispatch

**ZIP-COMPILATION-COMPILER-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/compiler.rs`

## Boundary and inputs

Accept a validated BuildPlan and evidence for the exact enrolled compiler, live authorization and resolved resource envelope. Verify the required target, stage inputs and structured arguments. Compose Terminal and Resources through their approved ports and retain current ownership in the attempt.

## Behavior and failure handling

Capture actual stage receipt, diagnostics, artifact evidence and group cleanup independently. Compiler exit zero is insufficient without required outputs. An unsupported compiler or missing mandatory control denies before dispatch. Unknown effects keep the original attempt for reconciliation.

## Acceptance

**ZIP-COMPILATION-COMPILER-T01.** Choose an unapproved compiler with the same displayed name and verify zero dispatch. Lose the output acknowledgement for an approved fixture and verify no terminal success without current evidence.
