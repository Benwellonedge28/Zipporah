#![forbid(unsafe_code)]
//! Pull delivery over a single append-only stream. The caller owns its checkpoint.
use foundation::limits::Limit;
use storage::{Entry, Journal};
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NoCapacity,
    Denied,
    Storage(storage::Error),
}
pub struct Subscription<'a> {
    journal: &'a Journal,
    cursor: u64,
    offered: Option<u64>,
}
impl<'a> Subscription<'a> {
    /// Keep at most one unacknowledged sequence. The caller reserves the
    /// memory for one maximum-size record before opening this subscription.
    pub fn new(
        journal: &'a Journal,
        after: u64,
        configured: Limit,
        admitted: Limit,
    ) -> Result<Self, Error> {
        if configured.ceiling().min(admitted.ceiling()) == 0 {
            return Err(Error::NoCapacity);
        }
        Ok(Self {
            journal,
            cursor: after,
            offered: None,
        })
    }
    pub fn poll(&mut self, authorized: impl Fn() -> bool) -> Result<Option<Entry>, Error> {
        if !authorized() {
            return Err(Error::Denied);
        }
        let next = self.journal.next(self.cursor).map_err(Error::Storage)?;
        if !authorized() {
            return Err(Error::Denied);
        }
        self.offered = next.as_ref().map(|v| v.sequence);
        Ok(next)
    }
    /// Advance only after the consumer has durably recorded successful processing.
    pub fn acknowledge(&mut self, sequence: u64) -> bool {
        if self.offered != Some(sequence) {
            return false;
        }
        self.cursor = sequence;
        self.offered = None;
        true
    }
    pub fn cursor(&self) -> u64 {
        self.cursor
    }
}
