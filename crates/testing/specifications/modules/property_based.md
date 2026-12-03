# Bounded deterministic properties

**ZIP-TESTING-PROPERTY-BASED-001 · v1.1 · Owner:** Testing maintainers. **Maturity:** D4 candidate for the scope below.

**Planned source:** `crates/testing/src/property_based.rs`

## Boundary and inputs

Bind exact property, generator edition, seed, normalization and shrink constraints to the candidate. Admit memory, generation and shrinking work before dispatch. Return immutable references to the observed counterexample and the replay metadata. Use ordinary synthetic application invariants.

## Behavior and failure handling

Try bounded reductions without overwriting original evidence. A minimized case is claimed only if it is observed to preserve the failure within the defined search and budget. Incomplete shrinking remains explicit. Replays verify toolchain, seed and generator before comparing result.

## Acceptance

**ZIP-TESTING-PROPERTY-BASED-T01.** Run the same allowed seed and generator twice and compare the observed synthetic invariant failure. Exhaust the shrink envelope and retain the original counterexample without claiming global minimality.
