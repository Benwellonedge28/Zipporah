# Typed hypothesis record

**ZIP-DEBUGGING-HYPOTHESIS-001 · v1.1 · Owner:** Debugging maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/debugging/src/hypothesis.rs`

## Boundary and inputs

Record a bounded proposed explanation tied to exact failure signature, reviewed candidate and supporting observations. Include a measurable predicted outcome, explicit discriminating or falsifying check and unresolved assumptions. Keep proposed, supported, contradicted and untested statuses distinct.

## Behavior and failure handling

A hypothesis changes status only after relevant qualified evidence under comparable inputs. Preserve competing explanations and earlier observations. An authorized synthetic check may test the claim but cannot introduce unrelated effects or automatically patch a repository.

## Acceptance

**ZIP-DEBUGGING-HYPOTHESIS-T01.** Observe a result contradicting the predicted behavior. Record it as contradicted without replacing the attached evidence. Leave a separate unexecuted check marked untested.
