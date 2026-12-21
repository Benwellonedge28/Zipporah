# Bounded Wasm adapter

**ZIP-PLUGINS-WASM-001 · v1.0 · Owner:** Plugins maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/plugins/src/wasm.rs`

## Required implementation behavior

Verify component version and imports, enforce memory and fuel, use supervised instance lifecycle and typed error mapping.

## Acceptance

**ZIP-PLUGINS-WASM-T01.** Fuel exhaustion terminates within approved runtime controls.

## Proposed decision port

Require component compatibility, exact imports and memory ceiling. Debit before execution, trap on underflow and interrupt on deadline independently of fuel. Confirm teardown before reuse.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the fuel predicate. Run the full scenario separately against the owning adapter.

```rust
#[allow(dead_code)]
type Id = [u8; 16];
#[allow(dead_code)]
type Hash = [u8; 32];

#[allow(dead_code)]
pub(crate) enum Failure {
    Invalid,
    Denied,
    Unsupported,
    Limit,
    Stale,
    Conflict,
    Cancelled,
    Unknown,
    InvalidSignature,
    ImportDenied,
    FuelExhausted,
    PluginRevoked,
    SandboxUnavailable,
    RollbackFailed,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn debit(&mut self, remaining: u64, cost: u64, memory_bytes: u64) -> Result<u64, Failure>;
}

#[test]
fn fuel_boundary() {
    let check = |remaining: u64, cost: u64| remaining >= cost;
    assert!(check(2, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Cost 5 with 4 left gives FuelExhausted and zero further instructions.
