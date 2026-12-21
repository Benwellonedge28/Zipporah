# Conditional edits

**ZIP-ENGINEERING-IMPLEMENTATION-EDITING-001 · v1.0 · Owner:** Engineering maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/engineering/src/implementation/editing.rs`

## Required implementation behavior

Resolve exact base and file identity, normalize scoped ranges and expected blob. Preserve unrelated work and refuse stale changes.

## Decision procedure

Resolve the path against the leased base, compare the exact preimage and sort half-open byte ranges by start. Reject overlapping replacements and duplicate insertion points. Apply right to left in scratch and compare untouched spans before staging.

The single-file UTF-8 adapter receives canonical rooted paths and bounded, authenticated preimage bytes from the repository lease. Compare bytes directly after checking the scoped path. Treat the output slice length as the admitted byte ceiling. Charge the original patch separately before decoding. Reject any shared start offset, including insertion and replacement at the same point. Adjacent spans may touch. Copy unchanged bytes directly into the private output from right to left. Sorting costs O(n log n) for n edits. Reconstruction is linear in admitted bytes. Discard scratch on any failure.

The result borrows only the private output. Recheck the lease, current blob and authority under the staging fence immediately before installation. A changed preimage invalidates the plan and previous verification. A changed result invalidates any evidence bound to the previous tree. No shared working file is writable here.

```rust
#![forbid(unsafe_code)]
#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Denied,
    PatchConflict,
    Invalid,
    Quota,
}
struct Edit<'a> {
    start: usize,
    end: usize,
    replacement: &'a str,
}
fn stage<'a>(
    target: &str,
    approved: &str,
    expected: &str,
    current: &str,
    edits: &mut [Edit<'_>],
    max_edits: usize,
    out: &'a mut [u8],
) -> Result<&'a str, Stop> {
    if target != approved {
        return Err(Stop::Denied);
    }
    if edits.len() > max_edits || current.len() > out.len() || expected.len() > out.len() {
        return Err(Stop::Quota);
    }
    if current != expected {
        return Err(Stop::PatchConflict);
    }
    if edits.is_empty() || edits.iter().any(|e| current.get(e.start..e.end).is_none()) {
        return Err(Stop::Invalid);
    }
    edits.sort_unstable_by_key(|e| e.start);
    if edits
        .windows(2)
        .any(|pair| pair[0].start == pair[1].start || pair[0].end > pair[1].start)
    {
        return Err(Stop::PatchConflict);
    }
    let mut left = out.len();
    let mut end = current.len();
    for e in edits.iter().rev() {
        let tail = &current.as_bytes()[e.end..end];
        for part in [tail, e.replacement.as_bytes()] {
            let pos = left.checked_sub(part.len()).ok_or(Stop::Quota)?;
            out[pos..left].copy_from_slice(part);
            left = pos;
        }
        end = e.start;
    }
    let pos = left.checked_sub(end).ok_or(Stop::Quota)?;
    out[pos..left].copy_from_slice(&current.as_bytes()[..end]);
    std::str::from_utf8(&out[pos..]).map_err(|_| Stop::Invalid)
}
#[test]
fn engineering_implementation_editing() {
    let mut buf = [0; 16];
    let mut edits = [
        Edit {
            start: 3,
            end: 4,
            replacement: "!",
        },
        Edit {
            start: 0,
            end: 1,
            replacement: "AB",
        },
    ];
    let base = "aéb";
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 2, &mut buf),
        Ok("ABé!")
    );
    assert_eq!(
        stage("b", "a", base, "changed", &mut edits, 2, &mut buf),
        Err(Stop::Denied)
    );
    assert_eq!(
        stage("a", "a", base, "changed", &mut edits, 2, &mut buf),
        Err(Stop::PatchConflict)
    );
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 2, &mut [0; 4]),
        Err(Stop::Quota)
    );
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 1, &mut buf),
        Err(Stop::Quota)
    );
    edits[0].end = 2;
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 2, &mut buf),
        Err(Stop::Invalid)
    );
    edits[0].end = 4;
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 2, &mut buf),
        Err(Stop::PatchConflict)
    );
    edits[0].end = 0;
    edits[1].start = 0;
    edits[1].end = 0;
    assert_eq!(
        stage("a", "a", base, base, &mut edits, 2, &mut buf),
        Err(Stop::PatchConflict)
    );
}
```

## Acceptance

**ZIP-ENGINEERING-IMPLEMENTATION-EDITING-T01.** Concurrent edit cannot be overwritten by stale exact blob.
