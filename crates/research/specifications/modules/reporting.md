# Traceable research report

**ZIP-RESEARCH-REPORTING-001 · v1.0 · Owner:** Research maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/research/src/reporting.rs`

## Required implementation behavior

List observed findings, exact source provenance, conflicting evidence and incomplete verification; preserve privacy and excerpt limits.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait ReportingDecision { fn publishable(&self, claim: Finding, citation: Option<Key>, private: bool, disclosure: bool) -> core::result::Result<Finding, Fault>; }`

Check disclosure before projecting anything. Downgrade Observed without a validated citation to Unknown. Preserve all other classes and source references. Charge excerpts across the whole report.

## Acceptance

**ZIP-RESEARCH-REPORTING-T01.** Report does not promote inferred claim to firsthand fact.

An Inferred claim with a valid citation remains Inferred. A restricted report without disclosure yields ScopeDenied.

Isolated predicate example for this fixture

```rust
#[test]
fn reporting_case() {
    let label = |s: &'static str, cite: bool| {
        if s == "observed" && !cite {
            "unknown"
        } else {
            s
        }
    };
    assert_eq!(label("inferred", true), "inferred");
}
```
