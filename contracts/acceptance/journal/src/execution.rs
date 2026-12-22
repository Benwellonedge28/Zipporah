use foundation::{cancellation::CancellationSource, limits::Limit};
use resources::Pool;
use runtime::{execute, Error as RunError, Gate};
use scheduler::{Error as QueueError, Job, Scheduler};
use std::{
    cell::Cell,
    fs,
    time::{Duration, Instant},
};
use storage::Journal;

fn job(n: u8, w: u8, source: &CancellationSource) -> Job {
    Job {
        id: [n; 16],
        workspace: [w; 16],
        bytes: 4,
        deadline: Instant::now() + Duration::from_secs(30),
        cancel: source.token(),
    }
}
fn create(dir: &std::path::Path, name: &str) -> Journal {
    Journal::create(&dir.join(name), Limit::inclusive(256), Limit::inclusive(3)).unwrap()
}
#[test]
fn dispatch_and_restart() {
    let dir = std::env::temp_dir().join(format!("zip-dispatch-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let pool = Pool::new(Limit::inclusive(10), 2).unwrap();
    let source = CancellationSource::new(1);
    let spaces = [[1; 16], [2; 16]];
    let cap = Limit::inclusive(2);
    let scan = Limit::inclusive(10);
    {
        let claims = create(&dir, "claims");
        let launches = create(&dir, "launches");
        let mut scheduler = Scheduler::restore(&claims, &spaces, cap, scan).unwrap();
        for (n, w) in [(1, 2), (2, 2), (3, 1), (4, 1)] {
            scheduler.enqueue(job(n, w, &source)).unwrap();
        }
        assert_eq!(scheduler.enqueue(job(5, 2, &source)), Err(QueueError::Full));
        assert_eq!(
            scheduler.enqueue(job(1, 2, &source)),
            Err(QueueError::Duplicate)
        );
        let hold = pool.reserve([99; 16], 8).unwrap();
        assert!(scheduler.claim(&pool, |_| true).unwrap().is_none());
        drop(hold);
        assert!(matches!(
            scheduler.claim(&pool, |_| false),
            Err(QueueError::Storage(storage::Error::Space))
        ));
        assert_eq!(pool.available(), 8);
        for expected in [1, 3, 2, 4] {
            let d = scheduler.claim(&pool, |_| true).unwrap().unwrap();
            assert_eq!(d.job.id, [expected; 16]);
            let gate = Gate {
                cancel: &d.job.cancel,
                deadline: d.job.deadline,
                authorized: &|| true,
            };
            let answer = execute(
                &launches,
                d.reservation,
                &gate,
                |_| true,
                |gate| {
                    assert_eq!(pool.available(), 4);
                    gate.check().unwrap();
                    (1..=10).sum::<u64>()
                },
            )
            .unwrap();
            assert_eq!(answer, 55);
            assert_eq!(pool.available(), 8);
        }
    }
    {
        let open = |name: &str| {
            Journal::open(&dir.join(name), Limit::inclusive(256), Limit::inclusive(3)).unwrap()
        };
        let claims = open("claims");
        let launches = open("launches");
        assert!(matches!(
            Scheduler::restore(&claims, &spaces, cap, cap),
            Err(QueueError::Full)
        ));
        let mut scheduler = Scheduler::restore(&claims, &spaces, cap, scan).unwrap();
        scheduler.enqueue(job(4, 1, &source)).unwrap();
        scheduler.enqueue(job(5, 2, &source)).unwrap();
        assert_eq!(
            scheduler.claim(&pool, |_| true).unwrap().unwrap().job.id,
            [5; 16]
        );
        assert!(matches!(
            scheduler.claim(&pool, |_| panic!()),
            Err(QueueError::Duplicate)
        ));
        let token = source.token();
        let gate = Gate {
            cancel: &token,
            deadline: Instant::now() + Duration::from_secs(30),
            authorized: &|| true,
        };
        let reserve = || pool.reserve([1; 16], 4).unwrap();
        assert_eq!(
            execute(&launches, reserve(), &gate, |_| panic!(), |_| panic!()),
            Err(RunError::AlreadyClaimed)
        );
        assert_eq!(pool.available(), 8);
    }
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn stop_and_revoke() {
    let dir = std::env::temp_dir().join(format!("zip-stop-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let launches = create(&dir, "launches");
    let source = CancellationSource::new(0);
    let pool = Pool::new(Limit::inclusive(4), 0).unwrap();
    let token = source.token();
    let deadline = Instant::now() + Duration::from_secs(30);
    let live = Cell::new(true);
    let gate = Gate {
        deadline,
        cancel: &token,
        authorized: &|| live.get(),
    };
    let reserve = |n| pool.reserve([n; 16], 4).unwrap();
    let expired = Gate {
        deadline: Instant::now(),
        ..gate
    };
    assert_eq!(
        execute(&launches, reserve(1), &expired, |_| panic!(), |_| panic!()),
        Err(RunError::Expired)
    );
    assert_eq!(
        execute(
            &launches,
            reserve(2),
            &gate,
            |_| {
                live.set(false);
                true
            },
            |_| panic!()
        ),
        Err(RunError::Denied)
    );
    live.set(true);
    assert_eq!(
        execute(
            &launches,
            reserve(3),
            &gate,
            |_| true,
            |_| {
                live.set(false);
                99
            }
        ),
        Err(RunError::Denied)
    );
    live.set(true);
    assert_eq!(
        execute(
            &launches,
            reserve(4),
            &gate,
            |_| true,
            |g| {
                source.cancel().unwrap();
                assert_eq!(g.check(), Err(RunError::Cancelled));
                41
            }
        ),
        Err(RunError::Cancelled)
    );
    assert_eq!(
        execute(&launches, reserve(5), &gate, |_| panic!(), |_| panic!()),
        Err(RunError::Cancelled)
    );
    assert_eq!(pool.available(), 4);
    drop(launches);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "subprocess driven by interrupted_launch"]
fn terminate() {
    let dir = std::path::PathBuf::from(std::env::var_os("ZIP_EXECUTION_DIR").unwrap());
    let before = std::env::var("ZIP_EXECUTION_PHASE").unwrap() == "before";
    let journal = create(&dir, "launch");
    let pool = Pool::new(Limit::inclusive(4), 0).unwrap();
    let source = CancellationSource::new(0);
    let checks = Cell::new(0);
    let gate = Gate {
        deadline: Instant::now() + Duration::from_secs(10),
        cancel: &source.token(),
        authorized: &|| {
            checks.set(checks.get() + 1);
            if before && checks.get() == 2 {
                std::process::exit(51)
            }
            true
        },
    };
    execute(
        &journal,
        pool.reserve([7; 16], 4).unwrap(),
        &gate,
        |_| true,
        |_| {
            fs::File::create_new(dir.join("started"))
                .unwrap()
                .sync_all()
                .unwrap();
            std::process::exit(52)
        },
    )
    .unwrap();
    panic!("missed interruption");
}
#[test]
fn interrupted_launch() {
    for (phase, exit) in [("before", 51), ("during", 52)] {
        let dir =
            std::env::temp_dir().join(format!("zip-interrupt-{}-{phase}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "execution::terminate"])
            .env("ZIP_EXECUTION_DIR", &dir)
            .env("ZIP_EXECUTION_PHASE", phase)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(exit));
        let journal = Journal::open(
            &dir.join("launch"),
            Limit::inclusive(256),
            Limit::inclusive(3),
        )
        .unwrap();
        let source = CancellationSource::new(0);
        let pool = Pool::new(Limit::inclusive(4), 0).unwrap();
        let gate = Gate {
            deadline: Instant::now() + Duration::from_secs(10),
            cancel: &source.token(),
            authorized: &|| true,
        };
        assert_eq!(
            execute(
                &journal,
                pool.reserve([7; 16], 4).unwrap(),
                &gate,
                |_| panic!(),
                |_| panic!()
            ),
            Err(RunError::AlreadyClaimed)
        );
        assert_eq!(dir.join("started").exists(), phase == "during");
        assert_eq!(journal.next(1).unwrap(), None);
        drop(journal);
        fs::remove_dir_all(dir).unwrap();
    }
}
