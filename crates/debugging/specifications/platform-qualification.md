# Debugger platform qualification

**ZIP-DEBUGGING-PLATFORM-001 · v1.0 · Owner:** Debugging maintainers. **Maturity:** D4 candidate. Proposed qualification plan.

This design qualifies only enrolled adapters and approved observations on owned local synthetic applications. Apply the [platform standard](../../../PORTABILITY_STANDARD.md), the [adapter selection rules](modules/adapters/mod.md) and the [conformance plan](cross-module-conformance.md). Historic evidence views never acquire live process authority.

## Binding and required probes

Pin debugger adapter, protocol or evidence edition, host execution profile, binary and ABI, symbol mapping revision, allowed typed operations, session scope, redaction policy and supervisor capabilities. Record exact probe input, expected and observed results, evidence references and refusal reason. One unsupported operation does not establish support or failure for other operations. An owned current stopped event is part of every live frame or variable observation.

| Required probe | Evidence and denial |
| --- | --- |
| Adapter negotiation | Qualified exact adapter and typed operation set. Unknown, ambiguous or out-of-scope selection causes zero setup operations. |
| Binary and source mapping | Verify symbol-to-binary and source-to-candidate bindings for a harmless synthetic frame. Wrong target or stale symbols leave attribution unavailable. |
| Observation generation | Publish an allowed observation for the current stop, then replace the stop generation before a separate publication. Withhold stale unpublished data. |
| Bounded disclosure | Prove redaction on a synthetic canary, separate source-location unknown from missing bytes, and record capture limit or gap. |
| Supervision and session settlement | Confirm stop and original-intent recovery through the owning supervisor. Keep unsettled cleanup visible after cancellation and prevent replay from issuing a second effect. |

## Adapter review

Use the [DAP](modules/adapters/dap.md) fixtures for request correlation and generation checks. Use [GDB](modules/adapters/gdb.md) for typed local observation and capability refusal. Use [LLDB](modules/adapters/lldb.md) for exact target and symbol binding. Also use [VARIABLE-T02](modules/variable.md) and [SESSION-T01](modules/session.md) for stale observations and original-intent settlement.

Record actual locally executed fixture evidence before assigning support on any target. Mark known inability Unsupported and missing observation Unavailable. Requalification is required after protocol, symbol, supervisor or required policy changes. Native debugger support remains an open qualification item.
