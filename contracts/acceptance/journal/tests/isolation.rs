#![forbid(unsafe_code)]
use foundation::{cancellation::CancellationSource, limits::Limit};
use resources::Pool;
use runtime::{isolation::*, Gate};
use std::{
    fs,
    path::Path,
    process::{self, Command},
    time::{Duration, Instant},
};
use storage::Journal;

const B: Binding = Binding {
    installation: [1; 16],
    attempt: [2; 16],
    locator: [3; 16],
    adapter_edition: [4; 16],
    reserved_bytes: 64,
};
const ALL: Controls = Controls {
    process_tree: true,
    filesystem: true,
    network: true,
    accounting: true,
    restart_inspection: true,
};
struct Host {
    caps: Controls,
    observation: Observation,
    prepared: bool,
    starts: u8,
}
impl Host {
    fn new() -> Self {
        Self {
            caps: ALL,
            observation: Observation::Blocked(B, ALL),
            prepared: false,
            starts: 0,
        }
    }
}
impl Adapter for Host {
    fn edition(&self) -> [u8; 16] {
        B.adapter_edition
    }
    fn capabilities(&self) -> Controls {
        self.caps
    }
    fn prepare_blocked(&mut self, _: Binding) -> bool {
        self.prepared = true;
        true
    }
    fn inspect(&self, _: Binding) -> Observation {
        self.observation
    }
    fn dispatch(&mut self, _: Binding) {
        if let Ok(point) = std::env::var("ZIP_ISOLATION_TEST_POINT") {
            if point == "before" {
                process::exit(71)
            }
            fs::File::create_new("body").unwrap().sync_all().unwrap();
            process::exit(72)
        }
        self.starts += 1;
        self.observation = Observation::Unknown;
    }
}
fn journal(path: &Path, new: bool) -> Journal {
    let open = if new { Journal::create } else { Journal::open };
    open(path, Limit::inclusive(256), Limit::inclusive(3)).unwrap()
}
fn launch(
    slot: &mut Slot,
    host: &mut Host,
    hold: &resources::Reservation,
) -> Result<Observation, Failure> {
    let source = CancellationSource::new(1);
    let gate = Gate {
        deadline: Instant::now() + Duration::from_secs(5),
        cancel: &source.token(),
        authorized: &|| true,
    };
    slot.launch(host, hold, &gate, |_| true)
}
#[test]
fn missing_controls_and_lost_locator() {
    let dir = std::env::temp_dir().join(format!("zip-isolation-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let pool = Pool::new(Limit::inclusive(64), 0).unwrap();
    let hold = pool.reserve(B.attempt, 64).unwrap();
    let mut host = Host::new();
    {
        let mut j = journal(&dir.join("setup"), true);
        let mut slot = Slot::new(&mut j, B, ALL).unwrap();
        host.caps.filesystem = false;
        assert_eq!(
            launch(&mut slot, &mut host, &hold),
            Err(Failure::ContainmentUnavailable)
        );
        assert!(!host.prepared);
        assert_eq!(slot.state(), Ok(State::Empty));
        host.observation = Observation::Blocked(B, host.caps);
        host.caps = ALL;
        assert_eq!(
            launch(&mut slot, &mut host, &hold),
            Err(Failure::ContainmentUnavailable)
        );
        assert!(host.prepared);
        assert_eq!(host.starts, 0);
        assert_eq!(slot.state(), Ok(State::CleanupRequired));
        host.observation = Observation::AbsentAndSettled(B);
        slot.settle(&host, |_| true).unwrap();
    }
    let mut host = Host::new();
    {
        let mut j = journal(&dir.join("lost"), true);
        let mut slot = Slot::new(&mut j, B, ALL).unwrap();
        assert_eq!(
            launch(&mut slot, &mut host, &hold),
            Err(Failure::OutcomeUnknown)
        );
        assert_eq!(host.starts, 1);
        assert_eq!(slot.settle(&host, |_| true), Err(Failure::OutcomeUnknown));
    }
    {
        let mut j = journal(&dir.join("lost"), false);
        let stale = Binding {
            locator: [8; 16],
            ..B
        };
        assert_eq!(
            Slot::new(&mut j, stale, ALL).unwrap().state(),
            Err(Failure::Invalid)
        );
        let mut slot = Slot::new(&mut j, B, ALL).unwrap();
        assert_eq!(slot.state(), Ok(State::LaunchConsumed));
        host.observation = Observation::AbsentAndSettled(stale);
        assert_eq!(slot.settle(&host, |_| true), Err(Failure::OutcomeUnknown));
        assert_eq!(pool.available(), 0);
        host.observation = Observation::AbsentAndSettled(B);
        slot.settle(&host, |_| true).unwrap();
        assert_eq!(launch(&mut slot, &mut host, &hold), Err(Failure::Occupied));
        assert_eq!(host.starts, 1);
    }
    drop(hold);
    assert_eq!(pool.available(), 64);
    fs::remove_dir_all(dir).unwrap();
}
#[test]
#[ignore = "invoked by crash_recovery"]
fn crash_child() {
    let mut j = journal(Path::new("attempt"), true);
    let mut slot = Slot::new(&mut j, B, ALL).unwrap();
    let pool = Pool::new(Limit::inclusive(64), 0).unwrap();
    let hold = pool.reserve(B.attempt, 64).unwrap();
    launch(&mut slot, &mut Host::new(), &hold).unwrap();
}
#[test]
fn crash_recovery() {
    for (point, code) in [("before", 71), ("after", 72)] {
        let dir = std::env::temp_dir().join(format!("zip-claim-{point}-{}", process::id()));
        fs::create_dir(&dir).unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .current_dir(&dir)
            .args(["--exact", "crash_child", "--ignored"])
            .env("ZIP_ISOLATION_TEST_POINT", point)
            .status()
            .unwrap();
        assert_eq!(result.code(), Some(code));
        assert_eq!(dir.join("body").exists(), point == "after");
        let mut j = journal(&dir.join("attempt"), false);
        let mut slot = Slot::new(&mut j, B, ALL).unwrap();
        assert_eq!(slot.state(), Ok(State::LaunchConsumed));
        let pool = Pool::new(Limit::inclusive(64), 0).unwrap();
        let hold = pool.reserve(B.attempt, 64).unwrap();
        let mut host = Host::new();
        assert_eq!(launch(&mut slot, &mut host, &hold), Err(Failure::Occupied));
        assert_eq!(host.starts, 0);
        drop(j);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn revoked_after_claim_never_dispatches() {
    let dir = std::env::temp_dir().join(format!("zip-revoke-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let mut j = journal(&dir.join("slot"), true);
    let mut slot = Slot::new(&mut j, B, ALL).unwrap();
    let pool = Pool::new(Limit::inclusive(64), 0).unwrap();
    let hold = pool.reserve(B.attempt, 64).unwrap();
    let mut host = Host::new();
    let writes = std::cell::Cell::new(0);
    let source = CancellationSource::new(1);
    let gate = Gate {
        deadline: Instant::now() + Duration::from_secs(5),
        cancel: &source.token(),
        authorized: &|| writes.get() < 2,
    };
    let outcome = slot.launch(&mut host, &hold, &gate, |_| {
        writes.set(writes.get() + 1);
        true
    });
    assert_eq!(outcome, Err(Failure::Gate(runtime::Error::Denied)));
    assert_eq!(slot.state(), Ok(State::LaunchConsumed));
    assert_eq!(host.starts, 0);
    assert_eq!(launch(&mut slot, &mut host, &hold), Err(Failure::Occupied));
    host.observation = Observation::AbsentAndSettled(B);
    assert!(slot.settle(&host, |_| false).is_err());
    assert_eq!(slot.state(), Ok(State::LaunchConsumed));
    slot.settle(&host, |_| true).unwrap();
    assert_eq!(slot.state(), Ok(State::Settled));
    drop(j);
    fs::remove_dir_all(dir).unwrap();
}

fn ledger(j: &mut Journal, measured: u64) -> Ledger<'_> {
    Ledger::open(
        j,
        B.installation,
        Limit::inclusive(measured),
        16,
        Limit::inclusive(8),
    )
    .unwrap()
}
fn dispatch(l: &mut Ledger, b: Binding, host: &mut Host) -> Result<Observation, Failure> {
    let source = CancellationSource::new(1);
    let gate = Gate {
        deadline: Instant::now() + Duration::from_secs(5),
        cancel: &source.token(),
        authorized: &|| true,
    };
    l.launch(b, ALL, host, &gate, |_| true)
}
const SECOND: Binding = Binding {
    attempt: [8; 16],
    locator: [9; 16],
    ..B
};
#[test]
#[ignore = "invoked by ledger_restart"]
fn ledger_child() {
    let mut j = journal(Path::new("holds"), true);
    dispatch(&mut ledger(&mut j, 80), B, &mut Host::new()).unwrap();
}
#[test]
fn ledger_restart() {
    for (point, code) in [("before", 71), ("after", 72)] {
        let dir = std::env::temp_dir().join(format!("zip-holds-{point}-{}", process::id()));
        fs::create_dir(&dir).unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .current_dir(&dir)
            .args(["--exact", "ledger_child", "--ignored"])
            .env("ZIP_ISOLATION_TEST_POINT", point)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(code));
        assert_eq!(dir.join("body").exists(), point == "after");
        let path = dir.join("holds");
        let mut host = Host::new();
        {
            let mut j = journal(&path, false);
            let mut l = ledger(&mut j, 80);
            assert_eq!(l.available(), Ok(0));
            assert_eq!(
                l.unresolved().unwrap(),
                vec![Hold {
                    binding: B,
                    required: ALL,
                    state: State::LaunchConsumed
                }]
            );
            assert_eq!(dispatch(&mut l, B, &mut host), Err(Failure::Occupied));
            assert_eq!(dispatch(&mut l, SECOND, &mut host), Err(Failure::Capacity));
            host.observation = Observation::AbsentAndSettled(SECOND);
            assert_eq!(l.settle(B, &host, |_| true), Err(Failure::OutcomeUnknown));
            host.observation = Observation::AbsentAndSettled(B);
            assert!(l.settle(B, &host, |_| false).is_err());
            assert_eq!(l.available(), Ok(0));
            assert_eq!(host.starts, 0);
        }
        {
            let mut j = journal(&path, false);
            let mut l = ledger(&mut j, 40);
            assert_eq!(l.available(), Ok(0));
            l.settle(B, &host, |_| true).unwrap();
            l.settle(B, &host, |_| panic!()).unwrap();
            assert_eq!(l.available(), Ok(24));
            assert!(l.unresolved().unwrap().is_empty());
        }
        {
            let mut j = journal(&path, false);
            assert!(Ledger::open(
                &mut j,
                [99; 16],
                Limit::inclusive(80),
                16,
                Limit::inclusive(8)
            )
            .is_err());
            let mut l = ledger(&mut j, 80);
            assert_eq!(l.available(), Ok(64));
            assert_eq!(dispatch(&mut l, B, &mut host), Err(Failure::Occupied));
            assert_eq!(
                dispatch(
                    &mut l,
                    Binding {
                        locator: B.locator,
                        ..SECOND
                    },
                    &mut host
                ),
                Err(Failure::Occupied)
            );
            host.observation = Observation::Blocked(SECOND, ALL);
            assert_eq!(
                dispatch(&mut l, SECOND, &mut host),
                Err(Failure::OutcomeUnknown)
            );
            assert_eq!(l.available(), Ok(0));
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
#[test]
fn concurrent_admission_and_partial_setup() {
    let dir = std::env::temp_dir().join(format!("zip-pressure-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("holds");
    {
        let mut j = journal(&path, true);
        let l = std::sync::Mutex::new(ledger(&mut j, 144));
        let barrier = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for i in 10..18 {
                let l = &l;
                let barrier = &barrier;
                scope.spawn(move || {
                    let b = Binding {
                        attempt: [i; 16],
                        locator: [i + 10; 16],
                        ..B
                    };
                    let mut host = Host::new();
                    host.observation = Observation::Blocked(
                        b,
                        Controls {
                            network: false,
                            ..ALL
                        },
                    );
                    barrier.wait();
                    assert!(matches!(
                        dispatch(&mut l.lock().unwrap(), b, &mut host),
                        Err(Failure::Capacity | Failure::ContainmentUnavailable)
                    ));
                    assert_eq!(host.starts, 0);
                });
            }
        });
        assert_eq!(l.lock().unwrap().available(), Ok(0));
    }
    {
        let mut j = journal(&path, false);
        let mut l = Ledger::open(
            &mut j,
            B.installation,
            Limit::inclusive(144),
            16,
            Limit::inclusive(0),
        )
        .unwrap();
        let holds = l.unresolved().unwrap();
        assert_eq!(holds.len(), 2);
        for h in holds {
            assert_eq!(h.state, State::CleanupRequired);
            let mut host = Host::new();
            host.observation = Observation::AbsentAndSettled(h.binding);
            l.settle(h.binding, &host, |_| true).unwrap();
        }
        assert_eq!(l.available(), Ok(128));
        assert_eq!(
            dispatch(&mut l, B, &mut Host::new()),
            Err(Failure::Capacity)
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

impl StopAdapter for Host {
    fn request_stop(&mut self, _: Binding) {
        self.prepared = true;
    }
    fn wait_until(&mut self, _: Binding, _: Instant) {
        panic!("expired grace must not wait")
    }
    fn terminate_tree(&mut self, _: Binding) {
        self.observation = Observation::Unknown;
    }
}
fn stop_request(cause: Cause) -> Stop {
    Stop {
        cause,
        task_deadline: Instant::now(),
        control_deadline: Instant::now(),
        grace: Duration::MAX,
    }
}
#[test]
fn stop_recovery_keeps_first_cause_and_hold() {
    let dir = std::env::temp_dir().join(format!("zip-stop-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("ledger");
    let mut host = Host::new();
    {
        let mut j = journal(&path, true);
        let mut l = ledger(&mut j, 80);
        assert_eq!(dispatch(&mut l, B, &mut host), Err(Failure::OutcomeUnknown));
        host.observation = Observation::Running(B);
        host.prepared = false;
        let checks = std::cell::Cell::new(0);
        assert!(l
            .stop(
                B,
                stop_request(Cause::Shutdown),
                &mut host,
                || {
                    checks.set(checks.get() + 1);
                    checks.get() == 1
                },
                |_| true
            )
            .is_err());
        assert_eq!(l.stop_cause(B.attempt), Ok(None));
        assert!(!host.prepared);
        assert_eq!(
            l.stop(
                B,
                stop_request(Cause::Cancelled),
                &mut host,
                || true,
                |_| true
            ),
            Err(Failure::OutcomeUnknown)
        );
        assert!(host.prepared);
        assert_eq!(host.observation, Observation::Unknown);
        assert_eq!(l.available(), Ok(0));
    }
    {
        let mut j = journal(&path, false);
        let mut l = ledger(&mut j, 80);
        assert_eq!(
            l.unresolved().unwrap()[0].state,
            State::Stopping(Cause::Cancelled)
        );
        assert_eq!(
            l.stop(
                B,
                stop_request(Cause::Timeout),
                &mut host,
                || true,
                |_| true
            ),
            Err(Failure::OutcomeUnknown)
        );
        assert_eq!(l.available(), Ok(0));
        host.observation = Observation::AbsentAndSettled(B);
        l.stop(
            B,
            stop_request(Cause::Timeout),
            &mut host,
            || true,
            |_| true,
        )
        .unwrap();
        assert_eq!(l.stop_cause(B.attempt), Ok(Some(Cause::Cancelled)));
        assert_eq!(l.available(), Ok(64));
        l.stop(
            B,
            stop_request(Cause::Timeout),
            &mut host,
            || true,
            |_| panic!(),
        )
        .unwrap();
    }
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn clip_grace_before_adding() {
    let now = Instant::now();
    let mut req = Stop {
        cause: Cause::Shutdown,
        task_deadline: now + Duration::from_secs(2),
        control_deadline: now + Duration::from_secs(1),
        grace: Duration::MAX,
    };
    assert_eq!(req.deadline(now), req.control_deadline);
    req.grace = Duration::from_millis(5);
    assert_eq!(req.deadline(now), now + req.grace);
    req.task_deadline = now;
    assert_eq!(req.deadline(now), now);
}
