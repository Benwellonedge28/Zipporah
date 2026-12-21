# Local inference provider

**ZIP-INTELLIGENCE-PROVIDERS-LOCAL-001 · v1.0 · Owner:** Intelligence maintainers. **Maturity:** D4 candidate for the internal decision. Integration and independent review remain open.

**Planned source:** `crates/intelligence/src/providers/local.rs`

## Required implementation behavior

Use qualified local backend, measured device capacity and balanced lease. Local-only scope forbids external discovery or service invocation.

## Internal decision

Use the shared types, bounds, failure ordering and ownership rules in the [crate design](../../../DESIGN.md). The proposed module interface is

`pub(crate) trait ProvidersLocalDecision { fn local(&self, model: Key, qualified: bool, device_bytes: u64, leased_bytes: u64, requires_network: bool) -> core::result::Result<Key, Fault>; }`

Exclude any discovery or external service requirement. Reject unqualified models as NoRoute and insufficient device bytes as BudgetExceeded. Return the local model pin for leased use.

## Acceptance

**ZIP-INTELLIGENCE-PROVIDERS-LOCAL-T01.** Offline model run emits zero network traffic.

Run local with matched capacity and no network requirement. Expect the pin and zero traffic. An external dependency yields ScopeDenied.

Isolated predicate example for this fixture

```rust
#[test]
fn providers_local_case() {
    let local = |network: bool, bytes: u64| !network && bytes <= 512;
    assert!(local(false, 512) && !local(true, 1));
}
```
