# Build adapter negotiation

**ZIP-COMPILATION-ADAPTERS-MOD-001 · v1.1 · Owner:** Compilation maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/compilation/src/adapters/mod.rs`

## Boundary and inputs

Resolve an adapter by reviewed manifest family, exact executable edition, target and supported stages. Require explicit selection when several families qualify. A version string or file name alone does not qualify a toolchain. Record selected adapter digest and evidence in the plan.

## Behavior and failure handling

Before building check for qualified containment, compatible inputs and expected output kinds. Missing support returns unavailable. Keep generic execution an explicitly enrolled option. Adapter selection never constructs a shell request or downloads tools.

## Acceptance

**ZIP-COMPILATION-ADAPTERS-MOD-T01.** Give the resolver an unknown manifest and an ambiguous pair of allowed adapters. It emits no command. An explicitly selected qualified adapter returns the same plan under permuted discovery.
