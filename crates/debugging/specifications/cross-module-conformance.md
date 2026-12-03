# Debugging cross-module conformance

**ZIP-DEBUGGING-CONFORMANCE-001 · v1.0 · Owner:** Debugging maintainers. **Maturity:** D4 candidate. Planned fixtures.

Exercise the [implementation interfaces](implementation-interfaces.md) through an owned, isolated synthetic application. These sequences combine cases from the [requirements map](../../../contracts/requirements/modules/debugging.json). Fixture evidence stays scoped to the exact decoder, adapter, cause comparison, and candidate.

## Harness and recorded evidence

Pin the application candidate, binary and symbol edition, fixture inputs, exact runner and redaction policy. Use a supervised synthetic runtime with controlled generations, named checkpoints and fault schedules. Record session and attempt ordering, outstanding intents, stop and settlement receipts, authorized evidence cutoffs and effective budgets. A simulated provider outage or missing receipt is local test input. The harness issues no real provider call.

| Existing acceptance cases | Sequence | Required observations |
| --- | --- | --- |
| [ZIP-DEBUGGING-SESSION-T01](modules/session.md) and [ZIP-DEBUGGING-REPRODUCTION-T01](modules/reproduction.md) | Start one scoped attempt, expire the session while cleanup is pending and restart with a missing acknowledgement. | Original intent and charge survive. No new launch occurs and the supervisor retains unresolved cleanup. |
| [ZIP-DEBUGGING-DIAGNOSTIC-T01](modules/diagnostic.md) and [ZIP-DEBUGGING-REPRODUCTION-T01](modules/reproduction.md) | Run a benign fixture with a synthetic canary and an unknown span. Separately observe a comparable no-match and unavailable dependency. | Safe evidence omits the canary. Unknown span remains explicit. NotReproduced and Inconclusive remain distinct. |
| [ZIP-DEBUGGING-STACK-TRACE-T02](modules/stack_trace.md) and [ZIP-DEBUGGING-VARIABLE-T02](modules/variable.md) | Read qualified mock frames with two display budgets, then change the stopped-event revision before value publication. | Display truncation preserves captured frame identity. The outdated unpublished live value is withheld. |
| [ZIP-DEBUGGING-HYPOTHESIS-T02](modules/hypothesis.md) and [ZIP-DEBUGGING-ROOT-CAUSE-T02](modules/root_cause.md) | Feed a controlled synthetic parser comparison and a qualified contradiction under one prediction revision. Re-evaluate after the contradiction is resolved through its owning evidence. | Conflict blocks mechanism qualification while outstanding. A later scoped result cites its qualified discriminating observations and required alternatives. |
| [ZIP-DEBUGGING-REPAIR-T02](modules/repair.md), [ZIP-DEBUGGING-VALIDATION-T01](modules/validation.md) and [ZIP-DEBUGGING-REPORTING-T02](modules/reporting.md) | Change an approved file after proposal sealing. Evaluate a separate candidate without baseline reproduction and with a later verified failing regression. Render a bounded report. | First proposal is stale. Second candidate yields limited evidence then failure. The report retains candidate identities, observed failures and owned pending obligations. |

Measure launch count and release eligibility through the responsible native or mocked port. Report hypotheses, reproduction and observed repair verdicts independently. Native implementation evidence, platform-specific debugger qualification and independent review are pending.
