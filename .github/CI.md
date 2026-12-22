# Zipporah verification and delivery

The entry point is `ci.yml`. Pull requests, merge groups, main pushes, Monday runs at 04:17 UTC and manual runs invoke all 15 reusable checks in design §78. Require the **verified** job in branch protection. It fails if any check failed, was skipped or was cancelled. Individual checks also support manual diagnosis. PR jobs have read-only repository access and no deployment credentials.

The Rust pin must match the official stable compiler. Update `rust-toolchain.toml` when a new stable release lands. Every Rust workspace forbids unsafe code and denies debug macros, TODO and unimplemented placeholders. The policy checks compiled targets and scans tracked Rust files conservatively, including comments. Third-party crates have their own implementation policies. Review changes to both lockfiles, features, sources, licensing and build scripts before updating `locked.sha256` or `features.txt`. RustSec checks need network access. A failed advisory database fetch blocks verification.

The Linux matrix exercises Ubuntu 22.04 and 24.04. The fuzz job prints replayable seeds for the quantity and version checks. Run `cargo run --release --frozen -p journal --example probe -- fuzz 421` after fetching dependencies. Parser timings are informational. Allocation assertions and independent binary comparison are enforced. The packaged artifact is a source archive. Its queue example is rebuilt offline against prefetched crates. CI retains the candidate, CycloneDX inventory, benchmark samples and traceability report for 14 days.

## Release operations

Configure the **release-candidate** GitHub environment for main only, require independent reviewers and prevent self-review. Restrict changes to workflows and protected branches. GitHub Actions must permit the pinned actions, attestations, OIDC and draft release writes. Repository administrators own protection rules. The workflow files alone cannot configure them.

The release workflow refuses an unprotected ref and any rerun. It checks the run approval history for exactly one approval of the release-candidate environment by a user other than the initiating actor. Missing history, self-approval, rejection and an ambiguous response all block staging. It checks the exact file set and digests before attestation and rechecks the live protected main tip before creating the draft. If main advances, start a new dispatch.

From main, dispatch **Stage reviewed source candidate**. This repeats verification at the selected commit. After environment approval the isolated staging job checks the source revision and checksums, attests the files and creates a draft prerelease keyed by commit. It runs no candidate code with write credentials. Verify downloaded evidence with `sha256sum -c SHA256SUMS` and `gh attestation verify zipporah-source.tar.gz --repo Benwellonedge28/Zipporah`.

If staging is interrupted, inspect the draft, uploaded files and attestations for that commit before retrying. Reconcile partial uploads manually. The workflow rejects an existing draft and never overwrites releases. No public release, registry upload or production deployment is automated. Production promotion requires independent G01–G16 evidence and authorization under RELEASE_STANDARD.md. There is no production service target in this workspace.

The format job also compiles `.github/release_tests.rs` with stable Rust and executes the literal release checks using synthetic GitHub responses in a cleared environment. The tests cover job-only reruns, approval identity, protected branch drift, duplicate drafts and artifact integrity. They never need live repository credentials. Run locally on Linux with Bash, jq and GNU coreutils.

```sh
rustc --edition 2021 --test -Funsafe-code -Dwarnings .github/release_tests.rs -o /tmp/zipporah-release-tests
/tmp/zipporah-release-tests
```

The packaging job records the SHA-256 of `SHA256SUMS` in the run summary and passes it to staging as a reusable workflow output. Reviewers can compare that value with `sha256sum SHA256SUMS` on the downloaded candidate. The CI gate requires a well-formed digest. Staging verifies it before trusting any file checksums. This detects replacement of both the files and their manifest after packaging. It assumes the packaging job and GitHub job outputs are trusted.
