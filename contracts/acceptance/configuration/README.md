# Configuration reload and consumer checks

At base 42d9aac run `python3 check.py` with Python 3.11+ and rustc on PATH, then `python3 faults.py`. No network or Cargo dependencies are needed. The first command compiles unoptimized and optimized Rust tests. The second checks nine independent changes in disposable copies against named failing tests.

- ZIP-CONFIGURATION-LOADER-T01 and CFG-VAL-T03 exercise short reads, value rejection, policy and active byte limits, cancellation before publication, authority changes and 64 two-writer races with 128 reads each. Scheduling is uncontrolled. The model uses three normalized integers and a mutex. Input is already in memory. Production parsing, source authentication, digest provenance, allocation limits and revocation at effect time remain outside scope.
- ZIP-EVENTS-QUEUE-T01 covers item and byte reservations for new subscriptions using the published limit. Delivery, close and cursor persistence remain untested here.
- ZIP-RUNTIME-CONTROL-SHUTDOWN-T01 uses the eight deadline vectors in contracts/acceptance/runtime/drain-policy-fixtures.json. It checks acceptance and deadline selection, replay after reload, grace clipping and expiry. The model assumes one authorized operation. Intake, teardown, journal and lease effects require separate integration tests.

Defaults are read from configurations/defaults/limits.toml. These tests exercise reference behavior only. The linked product components remain planned.
