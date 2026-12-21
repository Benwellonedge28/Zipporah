# Bounded package validation

**ZIP-DEPLOYMENT-PACKAGE-001 · v1.0 · Owner:** Deployment maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/deployment/src/package.rs`

## Required implementation behavior

Check canonical manifest, expected entries, path confinement and admitted size before extracting to owned staging. No unsigned fallback where required.

## Local decision v1

The archive adapter must first reject links, special entries, platform aliases and any mismatch against the signed entry set. Scan the bounded regular-file list before opening destinations. Charge the quadratic duplicate scan and enforce the same expanded-byte cap while streaming into a confined root.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `admit`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Path,
    Size,
}
use Reject::*;

pub(crate) fn admit(entries: &[(&str, u64)], cap: u64) -> Result<u64, Reject> {
    if entries.is_empty() {
        return Err(Path);
    }
    let mut total = 0u64;
    for (i, &(name, n)) in entries.iter().enumerate() {
        if name.contains(['\\', ':', '\0'])
            || name.split('/').any(|x| matches!(x, "" | "." | ".."))
            || entries[..i].iter().any(|e| e.0 == name)
        {
            return Err(Path);
        }
        total = total
            .checked_add(n)
            .filter(|&v| v <= cap)
            .ok_or(Reject::Size)?;
    }
    Ok(total)
}
#[test]
fn example() {
    assert_eq!(admit(&[("a", 1), ("a", 1)], 3), Err(Path));
    assert_eq!(admit(&[("../a", 1)], 3), Err(Path));
    assert_eq!(admit(&[("a", 4)], 3), Err(Size));
    assert_eq!(admit(&[("a", 2), ("b", 1)], 3), Ok(3));
}
```

## Acceptance

**ZIP-DEPLOYMENT-PACKAGE-T01.** Traversal path or duplicate entry rejected before activation.
