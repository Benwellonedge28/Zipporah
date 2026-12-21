# Explicit discovery boundary

**ZIP-NETWORKING-DISCOVERY-001 · v1.0 · Owner:** Networking maintainers. **Maturity:** D4 candidate for the decision port. Independent review and service integration remain open.

**Planned source:** `crates/networking/src/discovery.rs`

## Required implementation behavior

Use approved static or network discovery with a bounded candidate set and scoped records. Discovery confers no access authority.

## Acceptance

**ZIP-NETWORKING-DISCOVERY-T01.** Offline discovery returns only permitted local results.

## Proposed decision port

Validate source permission first. Offline consult only authorized local records. Reject expired records, deduplicate by canonical identity and return the eligible count. Reject excess before inserting another candidate. Do not enroll peers.

Apply the [component rules](../../DESIGN.md) for dependency ownership, type meanings, admission, effect fencing and recovery. The test isolates the discovery predicate. Run the full scenario separately against the owning adapter.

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
    fn collect(
        &mut self,
        source: Id,
        offline: bool,
        candidates: &[Id],
        cap: u32,
    ) -> Result<u32, Failure>;
}

#[test]
fn discovery_boundary() {
    let check = |offline: bool, remote: bool| !offline || !remote;
    assert!(check(true, false));
    assert!(!check(true, true));
}
```

## Service fixture

Local A plus remote B offline yields count 1 with zero probes. Two unique local IDs with cap 1 give Limit.
