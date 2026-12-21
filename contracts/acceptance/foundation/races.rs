#![forbid(unsafe_code)]
use foundation::{
    cancellation::{CancellationSource, CancellationToken},
    error::FoundationError::ObserverLimit,
};
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering::SeqCst},
        Arc, Barrier,
    },
    task::{Context, Poll, Wake, Waker},
    thread,
};
struct Probe(CancellationToken, Arc<AtomicUsize>, Arc<AtomicUsize>);
impl Wake for Probe {
    fn wake(self: Arc<Self>) {
        assert_eq!(self.0.is_cancelled(), Ok(true));
        self.1.fetch_add(1, SeqCst);
    }
}
impl Drop for Probe {
    fn drop(&mut self) {
        self.0.is_cancelled().unwrap();
        self.2.fetch_add(1, SeqCst);
    }
}
fn probe(t: &CancellationToken) -> (Waker, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let (w, d) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    (
        Arc::new(Probe(t.clone(), w.clone(), d.clone())).into(),
        w,
        d,
    )
}
macro_rules! poll {
    ($f:expr,$w:expr) => {
        $f.as_mut().poll(&mut Context::from_waker(&$w))
    };
}
#[test]
fn can_01() {
    for first in [false, true] {
        let source = CancellationSource::new(1);
        let token = source.token();
        let mut f = token.cancelled();
        let (w, n, _) = probe(&token);
        let barrier = Barrier::new(2);
        thread::scope(|s| {
            let h = s.spawn(|| {
                barrier.wait();
                source.cancel().unwrap()
            });
            if first {
                assert!(poll!(f, w).is_pending())
            }
            barrier.wait();
            assert!(h.join().unwrap());
            assert_eq!(poll!(f, w), Poll::Ready(Ok(())));
            assert_eq!(poll!(f, w), Poll::Ready(Ok(())));
            assert_eq!(n.load(SeqCst), usize::from(first));
        });
    }
}
#[test]
fn can_02() {
    let source = CancellationSource::new(2);
    let t = source.token();
    let (a, x, _) = probe(&t);
    let (b, y, _) = probe(&t);
    let (c, z, _) = probe(&t);
    let (mut f, mut g, mut h) = (t.cancelled(), t.cancelled(), t.cancelled());
    assert!(poll!(f, a).is_pending());
    assert!(poll!(g, b).is_pending());
    drop(f);
    assert!(poll!(h, c).is_pending());
    source.cancel().unwrap();
    assert_eq!([x, y, z].map(|v| v.load(SeqCst)), [0, 1, 1]);
}
#[test]
fn can_03() {
    for _ in 0..64 {
        let source = CancellationSource::new(1);
        let t = source.token();
        let (w, n, _) = probe(&t);
        let mut f = t.cancelled();
        assert!(poll!(f, w).is_pending());
        let b = Barrier::new(2);
        let race = || {
            b.wait();
            source.cancel().unwrap()
        };
        thread::scope(|s| {
            let h = s.spawn(race);
            assert_ne!(race(), h.join().unwrap())
        });
        assert!(!source.cancel().unwrap());
        assert_eq!(n.load(SeqCst), 1);
    }
}
#[test]
fn can_04() {
    let source = CancellationSource::new(0);
    let t = source.token();
    let (w, n, _) = probe(&t);
    let mut f = t.cancelled();
    assert_eq!(poll!(f, w), Poll::Ready(Err(ObserverLimit)));
    source.cancel().unwrap();
    assert_eq!(poll!(f, w), Poll::Ready(Err(ObserverLimit)));
    assert_eq!(poll!(t.cancelled(), w), Poll::Ready(Ok(())));
    assert_eq!(n.load(SeqCst), 0);
    let source = CancellationSource::new(1);
    let t = source.token();
    let (w, n, _) = probe(&t);
    let mut f = t.cancelled();
    assert!(poll!(f, w).is_pending());
    drop(f);
    source.cancel().unwrap();
    assert_eq!(n.load(SeqCst), 0);
}
#[test]
fn can_05() {
    let source = CancellationSource::new(1);
    let t = source.token();
    let (a, x, d) = probe(&t);
    let (b, y, _) = probe(&t);
    let mut f = t.cancelled();
    assert!(poll!(f, a).is_pending());
    drop(a);
    assert!(poll!(f, b).is_pending());
    assert_eq!(d.load(SeqCst), 1);
    source.cancel().unwrap();
    assert_eq!(x.load(SeqCst), 0);
    assert_eq!(y.load(SeqCst), 1);
}

// In addition to the directed schedules, let poll and cancel contend for the lock.
// Whichever wins, a Pending first poll needs exactly one wake before the join.
#[test]
fn poll_against_cancel() {
    for run in 0..128 {
        let source = CancellationSource::new(1);
        let token = source.token();
        let mut waiter = token.cancelled();
        let (waker, wakes, _) = probe(&token);
        let b = Barrier::new(2);
        thread::scope(|s| {
            let canceller = s.spawn(|| {
                b.wait();
                if run % 2 == 0 {
                    thread::yield_now()
                }
                source.cancel()
            });
            b.wait();
            if run % 2 != 0 {
                thread::yield_now()
            }
            let first = poll!(waiter, waker);
            assert_eq!(canceller.join().unwrap(), Ok(true));
            let expected = match first {
                Poll::Pending => 1,
                Poll::Ready(Ok(())) => 0,
                Poll::Ready(Err(e)) => panic!("unexpected failure in iteration {run}: {e}"),
            };
            assert_eq!(wakes.load(SeqCst), expected, "iteration {run}");
            assert_eq!(poll!(waiter, waker), Poll::Ready(Ok(())));
            assert_eq!(poll!(waiter, waker), Poll::Ready(Ok(())));
            assert_eq!(source.cancel(), Ok(false));
            assert_eq!(wakes.load(SeqCst), expected);
        });
    }
}
