#![forbid(unsafe_code)]
//! Process-local accounting for trusted synchronous work. No system memory enforcement.
use foundation::limits::Limit;
use std::sync::atomic::{AtomicU64, Ordering};
pub struct Pool {
    available: AtomicU64,
    capacity: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Busy,
}
#[must_use]
pub struct Reservation<'a> {
    pool: &'a Pool,
    bytes: u64,
    job: [u8; 16],
}
impl Pool {
    pub fn new(measured: Limit, headroom: u64) -> Result<Self, Error> {
        let capacity = measured
            .ceiling()
            .checked_sub(headroom)
            .ok_or(Error::Invalid)?;
        Ok(Self {
            available: AtomicU64::new(capacity),
            capacity,
        })
    }
    pub fn available(&self) -> u64 {
        self.available.load(Ordering::Acquire)
    }
    pub fn reserve(&self, job: [u8; 16], bytes: u64) -> Result<Reservation<'_>, Error> {
        if job == [0; 16] || bytes == 0 || bytes > self.capacity {
            return Err(Error::Invalid);
        }
        self.available
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                n.checked_sub(bytes)
            })
            .map_err(|_| Error::Busy)?;
        Ok(Reservation {
            pool: self,
            bytes,
            job,
        })
    }
}
impl Reservation<'_> {
    pub fn job(&self) -> [u8; 16] {
        self.job
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}
impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        // The private non-cloneable reservation returns only its own successful debit.
        self.pool.available.fetch_add(self.bytes, Ordering::Release);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contention() {
        let pool = Pool::new(Limit::inclusive(11), 3).unwrap();
        let gate = std::sync::Barrier::new(16);
        std::thread::scope(|s| {
            for i in 1..=16 {
                let p = &pool;
                let barrier = &gate;
                s.spawn(move || {
                    let held = p.reserve([i; 16], 2);
                    barrier.wait();
                    assert_eq!(p.available(), 0);
                    barrier.wait();
                    drop(held);
                });
            }
        });
        assert_eq!(pool.available(), 8);
        assert!(matches!(pool.reserve([1; 16], 9), Err(Error::Invalid)));
    }
}
