//! Durable retry decisions for one job. The coordinator owns the dispatch ledger,
//! clock continuity and reconciliation. A due decision never grants a launch.
use storage::{Id, Journal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Transient,
    Permanent,
    Denied,
    Cancelled,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Uncertain,
    NoneCommitted,
    Compensated,
    ApprovedReplay(Id),
}
/// Supplied only from trusted persisted attempt results and occupancy evidence.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub attempt: Id,
    pub dispatched: u64,
    pub failure: Failure,
    pub released: bool,
    pub effect: Effect,
}
#[derive(Clone, Copy, Debug)]
pub struct Policy {
    pub max_attempts: u64,
    pub assignment_cap: u64,
    pub base_ms: u64,
    pub backoff_cap_ms: u64,
    pub jitter_ms: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Stop,
    Reconcile,
    WaitUntil(u64),
    Due,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Conflict,
    Random,
    Storage(storage::Error),
}
pub struct RetryLog<'a> {
    /// Dedicated to one immutable job. Keep exclusive through read and commit.
    pub journal: &'a mut Journal,
    pub job: Id,
    pub policy: Policy,
    pub deadline_ms: u64,
    pub scan_limit: u64,
}
fn encode(fields: &[u64], out: &mut Vec<u8>) {
    for v in fields {
        out.extend(v.to_be_bytes())
    }
}
fn number(bytes: &[u8]) -> Result<u64, Error> {
    Ok(u64::from_be_bytes(
        bytes.try_into().map_err(|_| Error::Invalid)?,
    ))
}
impl RetryLog<'_> {
    /// Use elapsed milliseconds in the original job clock domain. Refuse recovery
    /// without clock continuity. The injected draw must be uniform on 0..=bound.
    pub fn decide(
        &mut self,
        result: Outcome,
        now_ms: u64,
        draw: impl FnOnce(u64) -> Option<u64>,
        admit: impl FnOnce(u64) -> bool,
    ) -> Result<Decision, Error> {
        let p = self.policy;
        let cap = p.max_attempts.min(p.assignment_cap);
        if self.job == [0; 16] || result.attempt == [0; 16] || result.dispatched == 0 {
            return Err(Error::Invalid);
        }
        if !result.released || result.effect == Effect::Uncertain {
            return Ok(Decision::Reconcile);
        }
        if result.failure != Failure::Transient
            || result.dispatched >= cap
            || now_ms >= self.deadline_ms
        {
            return Ok(Decision::Stop);
        }
        if result.dispatched > self.scan_limit {
            return Err(Error::Invalid);
        }
        let (tag, effect) = match result.effect {
            Effect::NoneCommitted => (1, [0; 16]),
            Effect::Compensated => (2, [0; 16]),
            Effect::ApprovedReplay(id) if id != [0; 16] => (3, id),
            _ => return Err(Error::Invalid),
        };
        // Version 1 only accepts released, transient failures. Bind the original
        // job, deadline and resolved policy across every dispatch.
        let mut record = b"retry1:transient:released".to_vec();
        record.extend(self.job);
        let base = p.base_ms.min(p.backoff_cap_ms);
        encode(&[cap, base, p.jitter_ms, self.deadline_ms], &mut record);
        let prefix = record.len();
        record.push(tag);
        record.extend(effect);
        encode(&[result.dispatched], &mut record);
        let mut after = 0;
        let mut previous_wake = 0;
        while let Some(e) = self.journal.next(after).map_err(Error::Storage)? {
            if e.sequence > result.dispatched
                || e.key != e.transaction
                || e.key != e.event
                || e.bytes.len() != record.len() + 16
                || e.bytes[..prefix] != record[..prefix]
            {
                return Err(Error::Conflict);
            }
            let n = record.len();
            let start = number(&e.bytes[n..n + 8])?;
            let wait = number(&e.bytes[n + 8..])?;
            let wake = start.checked_add(wait).ok_or(Error::Invalid)?;
            if start < previous_wake
                || start > now_ms
                || wake >= self.deadline_ms
                || wait < base
                || wait - base > p.jitter_ms
                || number(&e.bytes[n - 8..n])? != e.sequence
            {
                return Err(Error::Invalid);
            }
            if e.sequence == result.dispatched {
                if e.key != result.attempt
                    || e.bytes[..n] != record
                    || self
                        .journal
                        .next(e.sequence)
                        .map_err(Error::Storage)?
                        .is_some()
                {
                    return Err(Error::Conflict);
                }
                return Ok(if wake <= now_ms {
                    Decision::Due
                } else {
                    Decision::WaitUntil(wake)
                });
            }
            if e.key == result.attempt {
                return Err(Error::Conflict);
            }
            previous_wake = wake;
            after = e.sequence;
        }
        if after != result.dispatched - 1 || now_ms < previous_wake {
            return Err(Error::Conflict);
        }
        let jitter = if p.jitter_ms == 0 {
            0
        } else {
            draw(p.jitter_ms)
                .filter(|v| *v <= p.jitter_ms)
                .ok_or(Error::Random)?
        };
        let Some(wait) = base.checked_add(jitter) else {
            return Ok(Decision::Stop);
        };
        let Some(wake) = now_ms.checked_add(wait).filter(|t| *t < self.deadline_ms) else {
            return Ok(Decision::Stop);
        };
        encode(&[now_ms, wait], &mut record);
        let id = result.attempt;
        self.journal
            .insert(id, id, id, &record, admit)
            .map_err(Error::Storage)?;
        Ok(if wait == 0 {
            Decision::Due
        } else {
            Decision::WaitUntil(wake)
        })
    }
}
