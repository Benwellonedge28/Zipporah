# Foundation interface rehearsal

The reference tree implements the signatures of the 26 [Foundation modules](../../../crates/foundation/DESIGN.md) in isolation. The [case catalog](fixtures.json) remains the acceptance authority. This tree has no production registration. Treat its source and results as design evidence. Production qualification still requires the actual workspace, approved dependencies and independent review.

Run `sh check.sh /absolute/path/to/uuid.crate` from this directory with rustc, rustfmt, GNU timeout, tar and sha256sum. The check compiles the dependency without features, then the reference library, downstream tests and isolated negative consumers. A negative case passes only when compilation fails with the expected diagnostic. The unsafe example is generated only in a temporary file and never runs. The cancellation executable has a 30 second harness timeout. Use the accompanying case report for coverage limits.

## Reproducibility and boundaries

- UUID 1.29.3 comes from https://static.crates.io/crates/uuid/uuid-1.29.3.crate under Apache-2.0 OR MIT. The script checks the crates.io index SHA-256 before extraction. No optional feature, build script or additional crate is used here. The upstream source includes unsafe code in fmt.rs, macros.rs and non_nil.rs. Review reachable code, advisories, supported platforms, licenses and the resolved Cargo graph before any production adoption.
- The integer reference uses u128 arithmetic for 1,024 sets of 32 charges with seed 17. Digest representation uses seed 47 for 4,096 round trips. Identifier mutation visits all 256 byte values at each of 36 positions in one canonical example.
- The cancellation suite uses directed schedules, 64 two-thread races, registration replacement, capacity recovery and reentrant wake and drop probes. It samples interleavings. It does not establish a latency bound or exhaust schedules.
- The reference uses borrowed canonical namespace text for equality. No new public namespace trait is required. Shared values confer no authorization.
- Negative compilation checks crate-level unsafe rejection only. Workspace lint inheritance, allocator instrumentation, calendar and provenance codecs, and the application wire adapter require separate evidence.
