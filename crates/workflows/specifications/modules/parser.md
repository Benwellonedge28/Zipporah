# Bounded workflow decode

**ZIP-WORKFLOWS-PARSER-001 · v1.0 · Owner:** Workflows maintainers. **Maturity:** D4 candidate for the local decision. Integration and independent review remain open.

**Planned source:** `crates/workflows/src/parser.rs`

## Required implementation behavior

Charge document bytes, reject duplicate keys and unsupported schema, produce typed immutable definition with origin and digest. No shell or template expression evaluation.

## Decision contract

Count source bytes before TOML decoding. Reject repeated keys even when values agree. Preserve the exact input digest and origin in an immutable parse result. Treat interpolation and command text only as data and reject them where a typed reference is required.

The [component design](../../DESIGN.md) defines the caller and admission boundary. The example mirrors only the relevant [error variants](error.md). The success type records the next permitted local action. It grants no external authority.

```rust
#![forbid(unsafe_code)]
#[derive(Clone, Copy)]
struct Observation {
    bytes: u64,
    admitted: u64,
    utf8: bool,
    duplicate: bool,
    schema: u64,
    keys_known: bool,
}
#[derive(Debug, Eq, PartialEq)]
enum WorkflowError {
    ExpansionLimit,
    InvalidDefinition,
    UnsupportedVersion,
}
#[derive(Debug, Eq, PartialEq)]
struct FreezeParsedInput;
fn decide(
    Observation {
        bytes,
        admitted,
        utf8,
        duplicate,
        schema,
        keys_known,
    }: Observation,
) -> Result<FreezeParsedInput, WorkflowError> {
    if bytes > admitted {
        return Err(WorkflowError::ExpansionLimit);
    }
    if !utf8 || duplicate {
        return Err(WorkflowError::InvalidDefinition);
    }
    if schema != 1 {
        return Err(WorkflowError::UnsupportedVersion);
    }
    if !keys_known {
        return Err(WorkflowError::InvalidDefinition);
    }
    Ok(FreezeParsedInput)
}
#[test]
fn decisions() {
    let valid = Observation {
        bytes: 32,
        admitted: 32,
        utf8: true,
        duplicate: false,
        schema: 1,
        keys_known: true,
    };
    assert_eq!(decide(valid), Ok(FreezeParsedInput));
    assert_eq!(
        decide(Observation { bytes: 33, ..valid }),
        Err(WorkflowError::ExpansionLimit)
    );
    assert_eq!(
        decide(Observation {
            duplicate: true,
            ..valid
        }),
        Err(WorkflowError::InvalidDefinition)
    );
    assert_eq!(
        decide(Observation { schema: 2, ..valid }),
        Err(WorkflowError::UnsupportedVersion)
    );
    assert_eq!(
        decide(Observation {
            keys_known: false,
            ..valid
        }),
        Err(WorkflowError::InvalidDefinition)
    );
}
```

## Acceptance

**ZIP-WORKFLOWS-PARSER-T01.** Malformed input yields typed parse failure before compilation.
