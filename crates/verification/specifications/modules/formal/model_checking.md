# Budgeted state exploration

**ZIP-VERIFICATION-FORMAL-MODEL-CHECKING-001 · v1.0 · Owner:** Verification maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/verification/src/formal/model_checking.rs`

## Required implementation behavior

Run deterministic exploration or qualified checker under resource/state budget. Distinguish valid proof, counterexample, exhaustion and unsupported.

## Decision procedure

For exhaustive success visit successors in stable key order and deduplicate exact states. Retain witnesses on violation. A live frontier cannot establish validity.

After checking the model digest and admission, use node zero as the initial state of this finite graph example. Require sorted, unique successor IDs in range and a total violation predicate. Visit the smallest pending ID, count distinct states and remove previously visited nodes from the frontier. A violation returns a witness state. The limit counts inspected states. At the exact limit a nonempty frontier is incomplete. Complete applies only to the supplied closed model. A missing transition relation or stale pin invalidates the input before exploration.

The fixed 64-state example uses two bitsets and linear time in nodes and edges. The owner must enforce tighter configured bounds and cancellation before accepting evidence. Production evidence includes the pinned model and replayable path to a violation.

```rust
#![forbid(unsafe_code)]
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Complete,
    Incomplete,
    Violation(usize),
    Unsupported,
}
fn explore(edges: &[&[usize]], bad: &[bool], limit: usize) -> Verdict {
    if edges.is_empty()
        || edges.len() > 64
        || edges.len() != bad.len()
        || edges.iter().any(|e| {
            e.len() > 64
                || e.windows(2).any(|w| w[0] >= w[1])
                || e.iter().any(|&n| n >= edges.len())
        })
    {
        return Verdict::Unsupported;
    }
    let mut pending = 1u64;
    let mut seen = 0u64;
    while pending != 0 {
        if seen.count_ones() as usize >= limit {
            return Verdict::Incomplete;
        }
        let n = pending.trailing_zeros() as usize;
        seen |= 1u64 << n;
        if bad[n] {
            return Verdict::Violation(n);
        }
        for &target in edges[n] {
            pending |= 1u64 << target;
        }
        pending &= !seen;
    }
    Verdict::Complete
}
#[test]
fn verification_formal_model_checking() {
    let graph: &[&[usize]] = &[&[1, 2], &[0, 2], &[2]];
    assert_eq!(explore(graph, &[false; 3], 2), Verdict::Incomplete);
    assert_eq!(explore(graph, &[false; 3], 3), Verdict::Complete);
    assert_eq!(
        explore(graph, &[false, true, true], 2),
        Verdict::Violation(1)
    );
    assert_eq!(explore(&[&[1]], &[false], 2), Verdict::Unsupported);
    assert_eq!(explore(&[&[]], &[false], 0), Verdict::Incomplete);
}
```

## Acceptance

**ZIP-VERIFICATION-FORMAL-MODEL-CHECKING-T01.** State bound reached is incomplete, never universal success.
