# Bounded deterministic properties

**ZIP-TESTING-PROPERTY-BASED-001 · v1.2 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/property_based.rs`

## Boundary and inputs

Bind exact property, generator edition, seed, normalization and shrink constraints to the candidate. Admit memory, generation and shrinking work before dispatch. Return immutable references to the observed counterexample and the replay metadata. Use ordinary synthetic application invariants.

## Behavior and failure handling

Try bounded reductions without overwriting original evidence. A minimized case is claimed only if it is observed to preserve the failure within the defined search and budget. Incomplete shrinking remains explicit. Replays verify toolchain, seed and generator before comparing result.

## Counterexample identity and shrinking

Pin the synthetic property, input domain, generator and ordering edition, seed and shrink rule. Bind each original and derived input to its own digest and recorded runner outcome. Keep generation and shrink work within independently resolved budgets.

Treat an observed counterexample, a complete qualified bounded run and incomplete exploration as separate outcomes. Only a shrink step with a qualified matching property failure may replace the displayed candidate. Retain the original evidence and describe minimality only within the evaluated ordered search.

## Review evidence pending

Before D5, the owning maintainers need implementation fixtures for stable generators, qualified shrink observations and replay fixtures and independent review against a pinned revision. See [Specification validation](../../../../DOCUMENTATION_VALIDATION.md).

## Acceptance

**ZIP-TESTING-PROPERTY-BASED-T01.** Run the same allowed seed and generator twice and compare the observed synthetic invariant failure. Exhaust the shrink envelope and retain the original counterexample without claiming global minimality.

**ZIP-TESTING-PROPERTY-BASED-T02.** Offer a smaller input that fails through a different assertion. Verify the original counterexample remains attributed and the smaller input is outside the qualified shrink result.
