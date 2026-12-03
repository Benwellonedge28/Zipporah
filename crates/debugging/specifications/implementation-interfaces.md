# Debugging implementation interfaces

**ZIP-DEBUGGING-INTERFACES-001 · v1.0 · Owner:** Debugging maintainers. **Maturity:** D4 candidate. Planned Rust interfaces.

The [crate design](../DESIGN.md) governs the Debugging boundary. These interfaces support evidence-led diagnosis for owned local synthetic application fixtures. Terminal owns supervision, Source Analysis supplies scoped source mappings, and Verification supplies qualified candidate and regression observations through composition. An engineering change owner independently reviews proposed patches.

## Interface and type ownership

These signatures use Rust-shaped pseudocode with module paths relative to the Debugging crate. Owned requests transfer values into the operation. Borrowed snapshots support read-only evaluation for the call. Use [Foundation cancellation](../../foundation/specifications/modules/cancellation.md) for `CancellationToken` and apply the [Rust interface standard](../../../API_STANDARD.md) when defining compiled ports and DTOs.

| Planned source | Operation and result | Validation and effects |
| --- | --- | --- |
| [diagnostic.rs](modules/diagnostic.md) | `normalize(input: diagnostic::ObservationInput) -> Result<diagnostic::QualifiedDiagnostic, error::DebuggingError>` | Decode bounded owned evidence under a pinned edition and apply redaction. |
| [session.rs](modules/session.md) | `claim(request: session::AttemptRequest) -> Result<session::AttemptIntent, error::DebuggingError>` | Check live scope, expected journal revision and budget. Commit charge and intent together. |
| [reproduction.rs](modules/reproduction.md) | `reproduce(request: reproduction::Reproduction, cancel: CancellationToken) -> Result<reproduction::ReproductionResult, error::DebuggingError>` | Dispatch only through the session and Terminal owners. Preserve original identity and cleanup when effects are uncertain. |
| [root_cause.rs](modules/root_cause.md) | `assess(input: &root_cause::EvidenceSnapshot) -> root_cause::CauseAssessment` | Reduce sealed comparable observations, known alternatives and contradictory evidence without starting an attempt. |
| [repair.rs](modules/repair.md) | `propose(input: repair::ProposalInput) -> Result<repair::RepairProposal, error::DebuggingError>` | Validate exact baseline, preimages and approved path scope. Return a reviewable immutable proposal. |
| [validation.rs](modules/validation.md) | `qualify(input: &validation::RepairEvidence) -> validation::RepairVerdict` | Check baseline reproduction, candidate evidence and required regressions from owning sources. |

## Required record shape

| Type | Required data | Construction authority |
| --- | --- | --- |
| `diagnostic::ObservationInput` and `diagnostic::QualifiedDiagnostic` | Source and candidate, attempt, decoder edition, bounded observation reference and redaction disposition. Qualified output carries the permitted failure signature and provenance. | Diagnostic decoder verifies and redacts under current authorization |
| `session::AttemptRequest` and `session::AttemptIntent` | Session and candidate, request identity, grant and expected revision. Intent records the durable budget charge, fence and supervisor binding. | Session owns claims and Terminal owns execution receipts |
| `reproduction::Reproduction` and `reproduction::ReproductionResult` | Plan binds approved fixture, comparison factor, signature and environment. Result carries verified attempt observation, comparison outcome and separate settlement status. | Reproduction projects matching evidence under the original attempt |
| `root_cause::EvidenceSnapshot` and `root_cause::CauseAssessment` | Hypothesis revisions, qualified trace intervals, alternatives and evidence cutoff. Assessment records outcome, scoped mechanism evidence and uncertainty. | Cause assessor verifies the pinned comparison without effects |
| `repair::ProposalInput` and `repair::RepairProposal` | Baseline and preimages, reviewed scope, proposed bytes, evidence digest and verification plan. Proposal carries a patch digest and review eligibility. | Proposal owner seals a candidate for engineering review |
| `validation::RepairEvidence` and `validation::RepairVerdict` | Original and candidate tree, patch digest, comparable observations, applicable requirement evidence and regression results. Verdict retains reasons and missing evidence. | Validation owns its projection. Verification and engineering retain their independent authority. |

Attempt counters are scoped counts. Deadlines use the composed live clock and the resolved milliseconds key. On restart, retain durable attempt charges and obtain fresh time and authority. Persist qualified redacted observations and opaque scoped references, with separate typed states for unavailable or stale evidence. Native handles remain supervised.

## Effects and misuse checks

A historical projection cannot grant new target control. A supervisor receipt may establish a failed or completed attempt while cleanup remains pending. Report cancellation with that obligation intact. A versioned repair proposal carries no write permission or confirmed result. Compile downstream readers and negative probes for raw control and mutation constructors. See [cross-module conformance](cross-module-conformance.md) for evidence sequences. Full Rust type definitions, native adapter qualification and independent review remain pending.
