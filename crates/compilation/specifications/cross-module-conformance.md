# Compilation cross-module conformance

**ZIP-COMPILATION-CONFORMANCE-001 · v1.0 · Owner:** Compilation maintainers. **Maturity:** D4 candidate. Planned fixtures.

These scenarios compose existing mapped cases into a build pipeline. Use the [implementation interfaces](implementation-interfaces.md) and the [requirements map](../../../contracts/requirements/modules/compilation.json). Execute with local synthetic inputs and enrolled mock adapters first. Native adapter qualification requires supported platform evidence.

## Harness and recorded evidence

Start each scenario from a sealed candidate, exact adapter and toolchain identities, local dependency manifest, approved artifact rules and a dedicated rooted stage. Provide a synthetic journal with durable checkpoint and acknowledgement faults, Terminal process and group receipts, and a scoped immutable artifact store. Retain exact plan and attempt identities, policy edition, ordered dispatches, output and cache identities and unresolved cleanup. Inspect the owning source for each observation.

| Existing acceptance cases | Sequence | Required observations |
| --- | --- | --- |
| [ZIP-COMPILATION-TOOLCHAIN-T01](modules/toolchain.md) and [ZIP-COMPILATION-TARGET-T01](modules/target.md) | Seal plan A, change the compiler alone, then change the target alone in a separate run. Offer the original lookup result in both runs. | Different scope and key for each change. Original evidence cannot authorize dispatch or reuse. |
| [ZIP-COMPILATION-BUILD-T01](modules/build.md) and [ZIP-COMPILATION-VERIFICATION-T02](modules/verification.md) | Prestage an expected output, fail stage 1 and withhold group settlement. Replay the launch request. | One launch, zero dependent launches, failure visible with cleanup pending, zero accepted manifests. |
| [ZIP-COMPILATION-ARTIFACTS-T01](modules/artifacts.md) and [ZIP-COMPILATION-VERIFICATION-T01](modules/verification.md) | After a confirmed successful stage, submit stale content, altered bytes and then an exact manifest in separate runs. | Only the exact scoped manifest can qualify. Each rejected entry keeps its typed reason. |
| [ZIP-COMPILATION-CACHE-T01](modules/cache.md) and [ZIP-COMPILATION-BUILD-T01](modules/build.md) | Drop a verified promotion reply, recover the original intent, then race a valid conflicting manifest with a reader. | One recovered publication. The collision quarantines the key and a stale reader cannot return it after the final recheck. |
| [ZIP-COMPILATION-REPRODUCIBILITY-T02](modules/reproducibility.md) | Compare one dispatch under two aliases. Then compare two independent dispatches under the approved normalization rule. | Aliases yield insufficient evidence. Independent observations can support the declared normalized comparison with original digests retained. |

For cancellation before dispatch, inspect the durable fence and zero supervisor effects. For cancellation after possible dispatch, recover the original stage and prove group settlement before reuse. Budget failures use the resolved limits with no implicit widening. Fixture measurements and native Rust checks remain pending. Record the actual command, supported target, candidate commit, qualified artifacts and owner receipts in the implementation evidence.
