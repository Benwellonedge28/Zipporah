# Data model specification

**ZIP-DOCUMENTATION-DESIGN-DATA-MODEL-001 · v1.0 · Owner:** Documentation maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/documentation/src/design/data_model.rs`

## Required implementation behavior

Declare exact fields, ownership, validation, keying, portability and versioned wire representation. Explain absence and null separately where relevant.

## Decision contract

For each distinct field require an owner, type, unit, bounds, null and absence rule. Durable layouts also need key ordering, byte encoding, explicit schema version and a read compatibility decision. Zero denotes missing schema in the example.

The [component design](../../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](../error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    fields: u64,
    specified: u64,
    durable: bool,
    schema: u64,
    absence_distinct: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum DocumentationError {
    InvalidSection,
}
#[derive(Debug, Eq, PartialEq)]
struct DescribeRecord;
fn decide(
    Observation {
        fields,
        specified,
        durable,
        schema,
        absence_distinct,
    }: Observation,
) -> Result<DescribeRecord, DocumentationError> {
    if fields != specified || !absence_distinct {
        return Err(DocumentationError::InvalidSection);
    }
    if durable && schema == 0 {
        return Err(DocumentationError::InvalidSection);
    }
    Ok(DescribeRecord)
}
#[test]
fn decisions() {
    let valid = Observation {
        fields: 3,
        specified: 3,
        durable: true,
        schema: 1,
        absence_distinct: true,
    };
    assert_eq!(decide(valid), Ok(DescribeRecord));
    assert_eq!(
        decide(Observation {
            absence_distinct: false,
            ..valid
        }),
        Err(DocumentationError::InvalidSection)
    );
    assert_eq!(
        decide(Observation { schema: 0, ..valid }),
        Err(DocumentationError::InvalidSection)
    );
}
```

## Acceptance

**ZIP-DOCUMENTATION-DESIGN-DATA-MODEL-T01.** Missing durable record schema is flagged before implementation.
