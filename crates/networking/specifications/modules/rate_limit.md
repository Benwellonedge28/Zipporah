# Scoped request admission

**ZIP-NETWORKING-RATE-LIMIT-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/rate_limit.rs`

## Required implementation behavior

Reserve request rate credits per configured actor/provider scope using injected monotonic time. Honor bounded retry-after without granting new scope.

## Acceptance

**ZIP-NETWORKING-RATE-LIMIT-T01.** Concurrent requests cannot exceed capacity or advance quota after denial.

## Proposed decision port

Use a single actor and provider bucket. Refill by monotonic elapsed time under approved rate and capacity with checked arithmetic. Honor the later of local and server eligibility without extending deadline. Debit only after all checks. Return balance.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the rate predicate. Run the full scenario separately against the owning adapter.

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
    NetworkDenied,
    EndpointChanged,
    TlsFailure,
    Timeout,
    Offline,
    ResolutionFailed,
    Truncated,
    RateLimited,
}

#[allow(dead_code)]
pub(crate) trait Decision {
    fn charge(
        &mut self,
        actor: Id,
        provider: Id,
        available: u64,
        cost: u64,
        retry_after_ms: u64,
    ) -> Result<u64, Failure>;
}

#[test]
fn rate_boundary() {
    let check = |balance: u64, cost: u64| balance >= cost;
    assert!(check(2, 1));
    assert!(!check(1, 2));
}
```

## Service fixture

Race two cost 1 requests on balance 1 without elapsed time. One returns 0 and one RateLimited. Denied attempt cannot advance the refill timestamp.
