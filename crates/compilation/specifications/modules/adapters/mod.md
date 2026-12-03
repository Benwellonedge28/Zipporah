# Build adapter negotiation

**ZIP-COMPILATION-ADAPTERS-MOD-001 · v1.3 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/mod.rs`

## Boundary and inputs

Resolve an adapter by reviewed manifest family, exact executable edition, target and supported stages. Require explicit selection when several families qualify. A version string or file name alone does not qualify a toolchain. Record selected adapter digest and evidence in the plan.

## Behavior and failure handling

Before building check for qualified containment, compatible inputs and expected output kinds. Missing support returns unavailable. Keep generic execution an explicitly enrolled option. Adapter selection never constructs a shell request or downloads tools.

## Adapter selection and authority

Resolve the reviewed manifest family and requested operation against registered adapter identities and editions. A selection record binds target, toolchain, required stage and output capabilities, containment requirements and evidence format. A caller-supplied adapter name is only a selector until matched against enrollment.

Return no match, ambiguous match, missing proof or qualified selection. Validate all mandatory capabilities before handoff. The selected adapter prepares structured stages and the [compiler](../compiler.md) owns dispatch. Changes to selection inputs invalidate the old binding.

## Registry snapshot and compatibility decision

Select from one pinned registry revision. Match the manifest family, requested stage set, exact toolchain binding, target and required output classes. A requested adapter restricts the match to its exact enrolled identity. A single eligible implicit match can be recorded when policy permits. An ambiguous result requires an explicit reviewed selection. Unsupported requests, missing mandatory proof and absence of an enrolled adapter have separate outcomes.

Compatibility requires every mandatory capability and supported evidence edition when the plan is sealed. The adapter's output is a structured stage specification plus its evidence format binding. It cannot change the working root, authority or admitted effects on handoff. Any relevant registry or proof change invalidates the prior selection and requires revalidation before [compiler dispatch](../compiler.md).

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for registry matching, adapter schema and typed handoff fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance fixture definitions

Use isolated synthetic inputs. Record the candidate and fixture binding, owning receipt or verified absence of effect, and any outstanding cleanup under the existing acceptance ID.

| Existing acceptance case | Setup and operation | Required observations |
| --- | --- | --- |
| `ZIP-COMPILATION-ADAPTERS-MOD-T01` | Query an unknown family and then two eligible adapters A and B. Select A explicitly and permute enumeration. | The unknown and ambiguous requests carry no launch specification. The explicit selection produces identical bindings under both orders. |
| `ZIP-COMPILATION-ADAPTERS-MOD-T02` | Select A and withdraw its exact target proof while B remains eligible. | Report missing proof without substituting B or starting a stage. |

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MOD-T01.** Give the resolver an unknown manifest and an ambiguous pair of allowed adapters. It emits no command. An explicitly selected qualified adapter returns the same plan under permuted discovery.

**ZIP-COMPILATION-ADAPTERS-MOD-T02.** Enroll two adapters for one family, explicitly select one, then invalidate its target proof. Verify missing proof is returned without fallthrough.
