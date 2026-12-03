# Debugging service boundary

**ZIP-DEBUGGING-LIB-001 · v1.3 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/lib.rs`

## Boundary and inputs

Declare the [Debugging modules](../../DESIGN.md) and forbid unsafe first-party code. Expose typed observations, scoped sessions and qualified diagnosis ports. Keep direct debugger command transport, raw process handles and mutation constructors internal.

## Behavior and failure handling

Use Foundation, Terminal, Source Analysis and Verification as approved first-party dependencies. Compose effect authority and process ownership through enrolled interfaces. Read-only evidence analysis runs without launch, attachment or write permission. Import and DTO construction invoke no debugger.

## Observation and session interfaces

Expose read-only diagnostic and report projections separately from the composed session service. Validate inbound evidence identity and scope before treating it as qualified. Keep operations affecting the owned process behind [session](session.md) and the approved adapter interfaces. A serialized session identity is a reference to evidence. Any live operation requires current enrollment and permission at the owning service.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for downstream observation APIs and live authority checks and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-DEBUGGING-LIB-T01` | Compile a planned downstream Rust evidence reader with no adapter and a negative probe of private raw launch and attach constructors. | Authorized historical diagnostics remain readable with zero effects. Private constructors remain inaccessible. |
| `ZIP-DEBUGGING-LIB-T02` | Read an authorized closed-session report and use its reference to request a fresh variable read. | The live request is denied under the old session reference. |

## Acceptance

**ZIP-DEBUGGING-LIB-T01.** Compile a synthetic evidence reader without adapters initialized. Verify it can inspect authorized diagnostics but cannot access raw launch or attach constructors.

**ZIP-DEBUGGING-LIB-T02.** Read an authorized report after its session closes and verify that the same reference cannot authorize a fresh variable inspection.
