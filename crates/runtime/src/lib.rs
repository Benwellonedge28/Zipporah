#![forbid(unsafe_code)]
//! Cooperative synchronous executor for trusted work with no detached effects.
pub mod isolation;
use foundation::cancellation::CancellationToken;
use resources::Reservation;
use std::time::Instant;
use storage::{Insertion, Journal};
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Denied,
    Cancelled,
    Expired,
    AlreadyClaimed,
    Unavailable,
    Storage(storage::Error),
}
pub struct Gate<'a> {
    pub deadline: Instant,
    pub cancel: &'a CancellationToken,
    pub authorized: &'a dyn Fn() -> bool,
}
impl Gate<'_> {
    pub fn check(&self) -> Result<(), Error> {
        if !(self.authorized)() {
            return Err(Error::Denied);
        }
        if self.cancel.is_cancelled().map_err(|_| Error::Unavailable)? {
            return Err(Error::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(Error::Expired);
        }
        Ok(())
    }
}
/// A dedicated launch journal consumes each job identity once. An interrupted
/// launch remains fenced until separate reconciliation, even on proven absence.
pub fn execute<T>(
    launches: &Journal,
    reservation: Reservation<'_>,
    gate: &Gate<'_>,
    admit: impl FnOnce(u64) -> bool,
    body: impl FnOnce(&Gate<'_>) -> T,
) -> Result<T, Error> {
    gate.check()?;
    let id = reservation.job();
    let outcome = launches
        .insert_once(id, id, id, &reservation.bytes().to_be_bytes(), admit)
        .map_err(Error::Storage)?;
    if matches!(outcome, Insertion::Replay(_)) {
        return Err(Error::AlreadyClaimed);
    }
    gate.check()?;
    let result = body(gate);
    gate.check()?;
    Ok(result)
}
