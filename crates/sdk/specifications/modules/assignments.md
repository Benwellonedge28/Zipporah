# Typed assignment client

**ZIP-SDK-ASSIGNMENTS-001 · v1.0 · Owner:** Sdk maintainers. **Maturity:** D4 candidate for the local decision below. Integration and independent review remain open.

**Planned source:** `crates/sdk/src/assignments.rs`

## Required implementation behavior

Expose scoped create/read/transition requests with IDs, revision guards and safe mutation receipts.

## Local decision v1

Permit a repeat only for a proven unsent command with a supported stable key. A lost response requires receipt reconciliation even for create.

Use the [REST recovery contract](../../../../documentation/api/rest-v1.md) for peers advertising operation_lookup_v1. Keep the key stable across transport attempts. Local numeric handles below represent already validated identities. A deployment must bind the full identifiers and typed request before reading a stored outcome. The reference covers the decision after authentication and before response rendering.

Apply the [component boundary and evidence rules](../../DESIGN.md#local-decision-boundary) before invoking `retry_create`. This example defines the internal decision signature, branch order and expected values. It uses synthetic inputs and cannot establish live service behavior.

```rust
pub(crate) fn retry_create(sent: bool, receipt: bool, idempotent: bool) -> bool {
    !sent && !receipt && idempotent
}
#[test]
fn example() {
    assert_eq!(retry_create(false, false, true), true);
    assert_eq!(retry_create(true, false, true), false);
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
struct Binding {
    principal: u64,
    workspace: u64,
    key: u64,
    operation: u64,
    target: Option<u64>,
    digest: [u8; 32],
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum Lookup {
    Denied,
    Conflict,
    Unknown,
    Absent,
    Pending(u64),
    Settled(u64, u64),
}
fn lookup(
    authorized: bool,
    requested: Binding,
    record: Option<(Binding, Lookup)>,
    fenced_absence: bool,
) -> Lookup {
    if !authorized {
        return Lookup::Denied;
    }
    match record {
        Some((stored, _))
            if (requested.principal, requested.workspace, requested.key)
                != (stored.principal, stored.workspace, stored.key) =>
        {
            Lookup::Unknown
        }
        Some((stored, _)) if stored != requested => Lookup::Conflict,
        Some((_, outcome)) => outcome,
        None if fenced_absence => Lookup::Absent,
        None => Lookup::Unknown,
    }
}
#[test]
fn lost_acknowledgement() {
    let b = Binding {
        principal: 1,
        workspace: 2,
        key: 3,
        operation: 4,
        target: None,
        digest: [7; 32],
    };
    let mut submissions = 0;
    let mut record = None;
    for _ in 0..3 {
        if retry_create(submissions != 0, record.is_some(), true) {
            submissions += 1;
            record = Some((b, Lookup::Pending(6)));
        }
        assert_eq!(lookup(true, b, record, false), Lookup::Pending(6));
    }
    assert_eq!(submissions, 1);
    record = Some((b, Lookup::Settled(6, 8)));
    for _ in 0..2 {
        assert_eq!(lookup(true, b, record, false), Lookup::Settled(6, 8))
    }
    let changed = Binding {
        digest: [9; 32],
        ..b
    };
    assert_eq!(lookup(true, changed, record, false), Lookup::Conflict);
    assert_eq!(lookup(false, changed, record, false), Lookup::Denied);
    assert_eq!(
        lookup(true, Binding { workspace: 9, ..b }, record, false),
        Lookup::Unknown
    );
    assert_eq!(lookup(true, b, None, false), Lookup::Unknown);
    assert_eq!(lookup(true, b, None, true), Lookup::Absent);
    assert!(!retry_create(true, false, true));
    assert!(!retry_create(false, false, false));
}
```

## Acceptance

**ZIP-SDK-ASSIGNMENTS-T01.** Lost response requires reconciliation, not automatic second create.
