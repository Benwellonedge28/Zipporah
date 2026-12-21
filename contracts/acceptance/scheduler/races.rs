#![forbid(unsafe_code)]
use std::{
    env,
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{Barrier, Mutex},
    thread,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Reserving,
    Dispatched,
    Running,
    Recovering,
    Done,
}
use Phase::*;
struct Job {
    phase: Phase,
    revision: u64,
    epoch: u64,
    held: bool,
    stopped: bool,
    output: bool,
    reservations: u32,
    charges: u32,
    handoffs: u32,
    events: u32,
}
impl Job {
    fn new() -> Self {
        Self {
            phase: Ready,
            revision: 7,
            epoch: 3,
            held: false,
            stopped: false,
            output: false,
            reservations: 0,
            charges: 0,
            handoffs: 0,
            events: 0,
        }
    }
    fn claim(&mut self, revision: u64, authorized: bool) -> bool {
        if !authorized || self.stopped || self.phase != Ready || revision != self.revision {
            return false;
        }
        self.phase = Reserving;
        self.revision += 1;
        self.reservations += 1;
        true
    }
    fn reserve_reply(&mut self, known: bool, authorized: bool) -> bool {
        if self.phase != Reserving {
            return false;
        }
        self.held = true;
        if !known || !authorized || self.stopped {
            self.phase = Recovering;
            return false;
        }
        self.phase = Dispatched;
        self.charges += 1;
        true
    }
    fn launch(&mut self, epoch: u64, installed: bool, authorized: bool) -> bool {
        if self.phase != Dispatched || epoch != self.epoch {
            return false;
        }
        if !installed || !authorized || self.stopped {
            self.phase = Recovering;
            return false;
        }
        self.phase = Running;
        self.handoffs += 1;
        true
    }
    fn stage(&mut self, epoch: u64) -> Result<(), &'static str> {
        if epoch != self.epoch {
            return Err("LeaseLost");
        }
        if self.phase != Running || self.stopped || self.output {
            return Err("Closed");
        }
        self.output = true;
        Ok(())
    }
    fn stop(&mut self) {
        if self.phase != Done {
            self.stopped = true;
        }
    }
    fn settle(&mut self, absent: bool, metered: bool) -> Option<&'static str> {
        if !matches!(self.phase, Running | Recovering) {
            return None;
        }
        if !absent || !metered {
            self.phase = Recovering;
            return None;
        }
        self.held = false;
        self.phase = Done;
        self.events += 1;
        Some(if self.output {
            "Succeeded"
        } else if self.stopped {
            "Cancelled"
        } else {
            "Failed"
        })
    }
}
fn race<T: Send, S: Send>(
    job: &Mutex<S>,
    a: impl FnOnce(&mut S) -> T + Send,
    b: impl FnOnce(&mut S) -> T + Send,
) -> (T, T) {
    let gate = Barrier::new(2);
    thread::scope(|s| {
        let x = s.spawn(|| {
            gate.wait();
            a(&mut job.lock().unwrap())
        });
        gate.wait();
        let y = b(&mut job.lock().unwrap());
        (x.join().unwrap(), y)
    })
}
fn dispatched() -> Job {
    let mut j = Job::new();
    assert!(j.claim(7, true));
    assert!(j.reserve_reply(true, true));
    j
}
fn scheduling() {
    for _ in 0..128 {
        let job = Mutex::new(Job::new());
        let (a, b) = race(&job, |j| j.claim(7, true), |j| j.claim(7, true));
        assert_ne!(a, b);
        let mut j = job.into_inner().unwrap();
        assert!(j.reserve_reply(true, true));
        // Lost dispatch reply. Replays must not recover the launch permission.
        assert!(!j.claim(7, true));
        assert!(!j.claim(8, true));
        assert!(!j.reserve_reply(true, true));
        assert_eq!((j.reservations, j.charges, j.handoffs), (1, 1, 0));
        let job = Mutex::new(dispatched());
        let (launched, _) = race(
            &job,
            |j| j.launch(3, true, true),
            |j| {
                j.stop();
                false
            },
        );
        let mut j = job.into_inner().unwrap();
        assert_eq!(j.handoffs, u32::from(launched));
        assert!(!j.launch(3, true, true));
        assert!(j.stage(3).is_err());
        assert!(j.held);
        assert_eq!(j.settle(true, true), Some("Cancelled"));
        let mut j = dispatched();
        assert!(j.launch(3, true, true));
        let job = Mutex::new(j);
        let (accepted, _) = race(
            &job,
            |j| j.stage(3).is_ok(),
            |j| {
                j.stop();
                false
            },
        );
        finish(job.into_inner().unwrap(), accepted);
    }
    for first in [true, false] {
        let mut j = dispatched();
        assert!(j.launch(3, true, true));
        if first {
            j.stop()
        }
        assert_eq!(j.stage(3).is_ok(), !first);
        j.stop();
        finish(j, !first);
    }
    println!("128 claim, 128 launch/stop and 128 output/stop races plus both output orders passed");
}
fn finish(mut j: Job, accepted: bool) {
    assert_eq!(j.settle(false, true), None);
    assert!(j.held);
    assert_eq!(j.settle(true, false), None);
    assert!(j.held);
    assert_eq!(
        j.settle(true, true),
        Some(if accepted { "Succeeded" } else { "Cancelled" })
    );
    assert_eq!(j.settle(true, true), None);
    assert_eq!(j.events, 1);
    assert!(!j.held);
}
fn fences() {
    let mut j = Job::new();
    assert!(!j.claim(7, false));
    assert_eq!(j.reservations, 0);
    assert!(j.claim(7, true));
    assert!(!j.reserve_reply(false, false));
    assert_eq!(j.phase, Recovering);
    assert!(j.held);
    assert_eq!(j.handoffs, 0);
    assert!(!j.claim(8, true));
    assert_eq!(j.settle(false, true), None);
    assert!(j.held);
    let mut next = dispatched();
    next.epoch = 5;
    assert!(next.launch(5, true, true));
    assert_eq!(next.stage(3), Err("LeaseLost"));
    assert_eq!(next.events, 0);
    assert!(!next.output);
    println!("denied claim, ambiguous reservation and stale receipt passed");
}
#[derive(Clone, Copy)]
struct Retry {
    settled: bool,
    absent: bool,
    transient: bool,
    charges: u32,
    cap: u32,
    deadline: u64,
    wake: Option<u64>,
}
impl Retry {
    fn decide(&mut self, now: u64, draw: impl FnOnce() -> u64) -> Option<u64> {
        if self.wake.is_some() {
            return self.wake;
        }
        if !self.settled || !self.absent || !self.transient || self.charges >= self.cap {
            return None;
        }
        let wake = now.checked_add(15)?.checked_add(draw())?;
        if wake >= self.deadline {
            return None;
        }
        self.wake = Some(wake);
        self.wake
    }
}
fn retry() {
    let mut r = Retry {
        settled: true,
        absent: false,
        transient: true,
        charges: 1,
        cap: 2,
        deadline: 60,
        wake: None,
    };
    assert_eq!(r.decide(20, || panic!()), None);
    r.absent = true;
    for mut bad in [
        Retry {
            settled: false,
            ..r
        },
        Retry {
            transient: false,
            ..r
        },
        Retry { cap: 1, ..r },
    ] {
        assert_eq!(bad.decide(20, || 3), None);
    }
    for now in [42, 43, u64::MAX - 16, u64::MAX] {
        assert_eq!(r.decide(now, || 3), None);
    }
    for _ in 0..128 {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let draws = AtomicUsize::new(0);
        let pending = Mutex::new(r);
        let decide = |p: &mut Retry| {
            p.decide(20, || {
                draws.fetch_add(1, Ordering::SeqCst);
                3
            })
        };
        assert_eq!(race(&pending, decide, decide), (Some(38), Some(38)));
        assert_eq!(draws.load(Ordering::SeqCst), 1);
    }
    println!("128 concurrent duplicate retry races passed");
    assert_eq!(r.decide(20, || 3), Some(38));
    assert_eq!(r.decide(25, || panic!()), Some(38));
    println!("retry reconciliation, cap, deadline equality, overflow and jitter replay passed");
}
fn isolation() {
    for (installed, authorized, stop) in [
        (false, true, false),
        (true, false, false),
        (true, true, true),
        (true, true, false),
    ] {
        let mut j = dispatched();
        let mut child = Command::new(env::current_exe().unwrap())
            .arg("worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        if stop {
            j.stop()
        }
        if j.launch(3, installed, authorized) {
            child.stdin.take().unwrap().write_all(b"G").unwrap();
            assert_eq!(j.settle(false, true), None);
            assert!(j.held);
            assert_eq!(j.events, 0);
        }
        drop(child.stdin.take());
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        assert_eq!(
            result.stdout,
            if installed && authorized && !stop {
                b"body\n".as_slice()
            } else {
                b""
            }
        );
        assert!(j.settle(true, true).is_some());
        assert!(!j.held);
    }
    println!("4 gated child processes passed");
}
fn main() {
    if env::args().nth(1).as_deref() == Some("worker") {
        let mut token = [0];
        if std::io::stdin().read_exact(&mut token).is_ok() && token == *b"G" {
            println!("body")
        }
        return;
    }
    scheduling();
    fences();
    retry();
    isolation()
}
