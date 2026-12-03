# Build adapter negotiation

**ZIP-COMPILATION-ADAPTERS-MOD-001 · v1.2 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/mod.rs`

## Boundary and inputs

Resolve an adapter by reviewed manifest family, exact executable edition, target and supported stages. Require explicit selection when several families qualify. A version string or file name alone does not qualify a toolchain. Record selected adapter digest and evidence in the plan.

## Behavior and failure handling

Before building check for qualified containment, compatible inputs and expected output kinds. Missing support returns unavailable. Keep generic execution an explicitly enrolled option. Adapter selection never constructs a shell request or downloads tools.

## Adapter selection and authority

Resolve the reviewed manifest family and requested operation against registered adapter identities and editions. A selection record binds target, toolchain, required stage and output capabilities, containment requirements and evidence format. A caller-supplied adapter name is only a selector until matched against enrollment.

Return no match, ambiguous match, missing proof or selected explicitly. Validate all mandatory capabilities before handoff. The selected adapter prepares structured stages and the [compiler](../compiler.md) owns dispatch. Changes to selection inputs invalidate the old binding.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for registry matching, adapter schema and typed handoff fixtures and independent review against a pinned revision. See [Specification validation](../../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MOD-T01.** Give the resolver an unknown manifest and an ambiguous pair of allowed adapters. It emits no command. An explicitly selected qualified adapter returns the same plan under permuted discovery.

**ZIP-COMPILATION-ADAPTERS-MOD-T02.** Enroll two adapters for one family, explicitly select one, then invalidate its target proof. Verify missing proof is returned without fallthrough.
