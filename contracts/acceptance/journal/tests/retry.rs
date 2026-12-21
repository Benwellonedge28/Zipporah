#![forbid(unsafe_code)]
use foundation::limits::Limit;
use scheduler::retry::*;
use storage::Journal;
fn no_draw(_: u64) -> Option<u64> {
    panic!("unexpected redraw")
}
fn log(journal: &mut Journal) -> RetryLog<'_> {
    RetryLog {
        journal,
        job: [1; 16],
        deadline_ms: 100,
        scan_limit: 4,
        policy: Policy {
            max_attempts: 5,
            assignment_cap: 3,
            base_ms: 10,
            backoff_cap_ms: 9,
            jitter_ms: 4,
        },
    }
}
const FIRST: Outcome = Outcome {
    attempt: [2; 16],
    dispatched: 1,
    failure: Failure::Transient,
    released: true,
    effect: Effect::NoneCommitted,
};
fn fixture(name: &str, first: impl FnOnce(RetryLog), restart: impl FnOnce(RetryLog)) {
    let dir = std::env::temp_dir().join(format!("retry-{name}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("retry");
    let record = Limit::inclusive(256);
    let ops = Limit::inclusive(3);
    first(log(&mut Journal::create(&path, record, ops).unwrap()));
    restart(log(&mut Journal::open(&path, record, ops).unwrap()));
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn reconcile_restart_and_fence() {
    fixture(
        "restart",
        |mut l| {
            for blocked in [
                Outcome {
                    effect: Effect::Uncertain,
                    ..FIRST
                },
                Outcome {
                    released: false,
                    ..FIRST
                },
            ] {
                assert_eq!(
                    l.decide(blocked, 10, no_draw, |_| true),
                    Ok(Decision::Reconcile)
                );
            }
            assert!(l.journal.next(0).unwrap().is_none());
            assert_eq!(
                l.decide(FIRST, 10, Some, |_| true),
                Ok(Decision::WaitUntil(23))
            );
        },
        |mut l| {
            assert_eq!(
                l.decide(FIRST, 12, no_draw, |_| false),
                Ok(Decision::WaitUntil(23))
            );
            assert_eq!(l.decide(FIRST, 23, no_draw, |_| false), Ok(Decision::Due));
            let second = Outcome {
                attempt: [3; 16],
                dispatched: 2,
                effect: Effect::Compensated,
                ..FIRST
            };
            assert_eq!(
                l.decide(second, 22, no_draw, |_| true),
                Err(Error::Conflict)
            );
            assert_eq!(
                l.decide(second, 24, Some, |_| true),
                Ok(Decision::WaitUntil(37))
            );
            assert_eq!(l.decide(FIRST, 40, no_draw, |_| true), Err(Error::Conflict));
            assert_eq!(
                l.decide(
                    Outcome {
                        attempt: [4; 16],
                        dispatched: 3,
                        ..FIRST
                    },
                    40,
                    no_draw,
                    |_| true
                ),
                Ok(Decision::Stop)
            );
        },
    );
}
#[test]
fn reject_unsafe_or_unpersisted_waits() {
    fixture(
        "limits",
        |mut l| {
            for failure in [
                Failure::Permanent,
                Failure::Denied,
                Failure::Cancelled,
                Failure::Unknown,
            ] {
                assert_eq!(
                    l.decide(Outcome { failure, ..FIRST }, 0, no_draw, |_| true),
                    Ok(Decision::Stop)
                );
            }
            assert_eq!(l.decide(FIRST, 87, Some, |_| true), Ok(Decision::Stop));
            assert_eq!(
                l.decide(FIRST, 1, |_| Some(5), |_| true),
                Err(Error::Random)
            );
            l.policy.jitter_ms = u64::MAX;
            assert_eq!(l.decide(FIRST, 1, Some, |_| true), Ok(Decision::Stop));
            l.policy.jitter_ms = 0;
            assert!(matches!(
                l.decide(FIRST, 1, no_draw, |_| false),
                Err(Error::Storage(_))
            ));
        },
        |mut l| {
            assert!(l.journal.next(0).unwrap().is_none());
            l.policy.jitter_ms = 0;
            assert_eq!(
                l.decide(FIRST, 1, no_draw, |_| true),
                Ok(Decision::WaitUntil(10))
            );
        },
    );
}

#[test]
fn bind_effect_policy_and_clock() {
    let approved = Outcome {
        effect: Effect::ApprovedReplay([9; 16]),
        ..FIRST
    };
    fixture(
        "binding",
        |mut l| {
            assert_eq!(
                l.decide(approved, 20, Some, |_| true),
                Ok(Decision::WaitUntil(33))
            );
        },
        |mut l| {
            assert_eq!(
                l.decide(approved, 19, no_draw, |_| true),
                Err(Error::Invalid)
            );
            assert_eq!(
                l.decide(
                    Outcome {
                        effect: Effect::ApprovedReplay([8; 16]),
                        ..approved
                    },
                    33,
                    no_draw,
                    |_| true
                ),
                Err(Error::Conflict)
            );
            assert_eq!(
                l.decide(approved, 100, no_draw, |_| true),
                Ok(Decision::Stop)
            );
            l.deadline_ms = 101;
            assert_eq!(
                l.decide(approved, 33, no_draw, |_| true),
                Err(Error::Conflict)
            );
        },
    );
}
