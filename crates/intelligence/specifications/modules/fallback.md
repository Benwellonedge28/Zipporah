# Explicit fallback policy

**ZIP-INTELLIGENCE-FALLBACK-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/fallback.rs`

## Required implementation behavior

Fallback only among reviewed routes allowed for exact data and budget. Revalidate scope and classify partial requests; no remote escalation by default.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../DESIGN.md). The proposed module interface is

`pub(crate) trait FallbackDecision { fn next(&self, route: Route, reviewed: bool, disclosed: bool, sent: bool, reconciled: bool) -> core::result::Result<Key, Fault>; }`

Reject unreviewed routes and nonlocal disclosure without a fresh grant. A submitted request without reconciliation yields Partial. Require a qualified route and a renewed reservation for any retry.

## Acceptance

**ZIP-INTELLIGENCE-FALLBACK-T01.** Missing local provider cannot activate unapproved remote fallback.

An unavailable local route followed by an unreviewed cloud candidate yields ScopeDenied without remote activity.

Isolated predicate example for this fixture

```rust
#[test]
fn fallback_case() {
    let fallback =
        |reviewed: bool, remote: bool, disclosed: bool| reviewed && (!remote || disclosed);
    assert!(!fallback(false, true, true));
}
```
