//! Single-attempt containment protocol for trusted host adapters.
//! Use an exclusive installation ledger or a dedicated single-attempt slot.
//! No native adapter is qualified by this module.
use crate::{Error, Gate};
use storage::{Id, Insertion, Journal};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    pub installation: Id,
    pub attempt: Id,
    pub locator: Id,
    pub adapter_edition: Id,
    pub reserved_bytes: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Controls {
    pub process_tree: bool,
    pub filesystem: bool,
    pub network: bool,
    pub accounting: bool,
    pub restart_inspection: bool,
}
impl Controls {
    fn bits(self) -> u8 {
        u8::from(self.process_tree)
            | (u8::from(self.filesystem) << 1)
            | (u8::from(self.network) << 2)
            | (u8::from(self.accounting) << 3)
            | (u8::from(self.restart_inspection) << 4)
    }
    fn covers(self, required: Self) -> bool {
        self.bits() & required.bits() == required.bits()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    Blocked(Binding, Controls),
    Running(Binding),
    /// Requires independent proof of whole-tree absence and settled accounting.
    AbsentAndSettled(Binding),
    Unknown,
}
/// Implementations are part of the trusted supervisor. Never accept these
/// assertions from a worker. Preparation must keep all task code blocked.
pub trait Adapter {
    fn edition(&self) -> Id;
    fn capabilities(&self) -> Controls;
    fn prepare_blocked(&mut self, binding: Binding) -> bool;
    fn inspect(&self, binding: Binding) -> Observation;
    fn dispatch(&mut self, binding: Binding);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Empty,
    CleanupRequired,
    LaunchConsumed,
    Stopping(Cause),
    Settled,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    ContainmentUnavailable,
    OutcomeUnknown,
    Occupied,
    Capacity,
    Invalid,
    Gate(Error),
    Storage(storage::Error),
}
type Result<T> = std::result::Result<T, Failure>;
/// A slot is exclusively borrowed for the entire check/prepare/dispatch sequence.
/// The caller must retain the external reservation on every error until state
/// is proven Empty or Settled. Settled is never permission to relaunch.
pub struct Slot<'a> {
    journal: &'a mut Journal,
    binding: Binding,
    required: Controls,
    shared: Option<u64>,
}
impl<'a> Slot<'a> {
    pub fn new(journal: &'a mut Journal, binding: Binding, required: Controls) -> Result<Self> {
        validate(binding, required)?;
        Ok(Self {
            journal,
            shared: None,
            binding,
            required,
        })
    }
    fn record(&self, phase: u8) -> Vec<u8> {
        let b = self.binding;
        [
            if self.shared.is_some() {
                b"hold-v1".as_slice()
            } else {
                b"slot-v1".as_slice()
            },
            &[phase, self.required.bits()],
            &b.installation,
            &b.attempt,
            &b.locator,
            &b.adapter_edition,
            &b.reserved_bytes.to_be_bytes(),
        ]
        .concat()
    }
    pub fn state(&self) -> Result<State> {
        if self.shared.is_some() {
            let s = replay(self.journal, self.binding.installation)?;
            return Ok(s
                .entries
                .get(&self.binding.attempt)
                .map_or(State::Empty, |h| h.state));
        }
        let mut state = State::Empty;
        let mut cursor = 0;
        while let Some(row) = self.journal.next(cursor).map_err(Failure::Storage)? {
            let phase = row.key[0];
            if row.key != [phase; 16]
                || row.transaction != row.key
                || row.event != row.key
                || row.bytes != self.record(phase)
            {
                return Err(Failure::Invalid);
            }
            state = match (state, phase) {
                (State::Empty, 1) => State::CleanupRequired,
                (State::CleanupRequired, 2) => State::LaunchConsumed,
                (State::CleanupRequired | State::LaunchConsumed, 3) => State::Settled,
                _ => return Err(Failure::Invalid),
            };
            cursor = row.sequence;
        }
        Ok(state)
    }
    fn append(&mut self, phase: u8, admit: &impl Fn(u64) -> bool) -> Result<()> {
        let id = if let Some(cursor) = &mut self.shared {
            *cursor = cursor.checked_add(1).ok_or(Failure::Invalid)?;
            u128::from(*cursor).to_be_bytes()
        } else {
            [phase; 16]
        };
        match self
            .journal
            .insert_once(id, id, id, &self.record(phase), admit)
            .map_err(Failure::Storage)?
        {
            Insertion::Inserted(_) => Ok(()),
            Insertion::Replay(_) => Err(Failure::Occupied),
        }
    }
    fn verified(&self, host: &impl Adapter) -> Result<()> {
        match host.inspect(self.binding) {
            Observation::Blocked(b, installed)
                if b == self.binding && host.edition() == b.adapter_edition =>
            {
                if installed.covers(self.required) {
                    Ok(())
                } else {
                    Err(Failure::ContainmentUnavailable)
                }
            }
            _ => Err(Failure::OutcomeUnknown),
        }
    }
    pub fn launch(
        &mut self,
        host: &mut impl Adapter,
        reservation: &resources::Reservation<'_>,
        gate: &Gate<'_>,
        admit: impl Fn(u64) -> bool,
    ) -> Result<Observation> {
        if self.state()? != State::Empty {
            return Err(Failure::Occupied);
        }
        let b = self.binding;
        if reservation.job() != b.attempt || reservation.bytes() != b.reserved_bytes {
            return Err(Failure::Invalid);
        }
        self.dispatch(host, gate, admit)
    }
    fn dispatch(
        &mut self,
        host: &mut impl Adapter,
        gate: &Gate<'_>,
        admit: impl Fn(u64) -> bool,
    ) -> Result<Observation> {
        gate.check().map_err(Failure::Gate)?;
        let b = self.binding;
        if host.edition() != b.adapter_edition || !host.capabilities().covers(self.required) {
            return Err(Failure::ContainmentUnavailable);
        }
        self.append(1, &admit)?;
        gate.check().map_err(Failure::Gate)?;
        if !host.prepare_blocked(b) {
            return Err(Failure::ContainmentUnavailable);
        }
        self.verified(host)?;
        gate.check().map_err(Failure::Gate)?;
        self.append(2, &admit)?;
        self.verified(host)?;
        gate.check().map_err(Failure::Gate)?;
        host.dispatch(b);
        match host.inspect(b) {
            obs @ (Observation::Running(id) | Observation::AbsentAndSettled(id))
                if id == b && host.edition() == b.adapter_edition =>
            {
                Ok(obs)
            }
            _ => Err(Failure::OutcomeUnknown),
        }
    }
    /// Recovery can only inspect and settle. No path from recovery to dispatch.
    pub fn settle(&mut self, host: &impl Adapter, admit: impl Fn(u64) -> bool) -> Result<()> {
        match self.state()? {
            State::Empty => return Err(Failure::Invalid),
            State::Settled => return Ok(()),
            _ => {}
        }
        if host.edition() != self.binding.adapter_edition
            || host.inspect(self.binding) != Observation::AbsentAndSettled(self.binding)
        {
            return Err(Failure::OutcomeUnknown);
        }
        self.append(3, &admit)
    }
}

fn validate(binding: Binding, required: Controls) -> Result<()> {
    if [
        binding.installation,
        binding.attempt,
        binding.locator,
        binding.adapter_edition,
    ]
    .contains(&[0; 16])
        || binding.reserved_bytes == 0
        || !required.process_tree
        || !required.accounting
        || !required.restart_inspection
    {
        return Err(Failure::Invalid);
    }
    Ok(())
}
use foundation::limits::Limit;
use std::collections::{BTreeMap, BTreeSet};

/// Trusted, single-writer admission for a bounded installation journal.
/// Each registration is itself the debit. Only a settled row returns capacity.
pub struct Ledger<'a> {
    journal: &'a mut Journal,
    installation: Id,
    capacity: u64,
    attempts: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold {
    pub binding: Binding,
    pub required: Controls,
    pub state: State,
}
#[derive(Default)]
struct Snapshot {
    entries: BTreeMap<Id, Hold>,
    locators: BTreeSet<Id>,
    stops: BTreeMap<Id, Cause>,
    used: u64,
    cursor: u64,
}
fn decode(bytes: &[u8]) -> Result<Hold> {
    if bytes.len() != 81 || !bytes.starts_with(b"hold-v1") {
        return Err(Failure::Invalid);
    }
    let flags = bytes[8];
    if flags > 31 {
        return Err(Failure::Invalid);
    }
    let required = Controls {
        process_tree: flags & 1 != 0,
        filesystem: flags & 2 != 0,
        network: flags & 4 != 0,
        accounting: flags & 8 != 0,
        restart_inspection: flags & 16 != 0,
    };
    let id = |i: usize| bytes[i..i + 16].try_into().map_err(|_| Failure::Invalid);
    let binding = Binding {
        installation: id(9)?,
        attempt: id(25)?,
        locator: id(41)?,
        adapter_edition: id(57)?,
        reserved_bytes: u64::from_be_bytes(bytes[73..].try_into().map_err(|_| Failure::Invalid)?),
    };
    validate(binding, required)?;
    let state = match bytes[7] {
        1 => State::CleanupRequired,
        2 => State::LaunchConsumed,
        3 => State::Settled,
        4 => State::Stopping(Cause::Cancelled),
        5 => State::Stopping(Cause::Timeout),
        6 => State::Stopping(Cause::Shutdown),
        _ => return Err(Failure::Invalid),
    };
    Ok(Hold {
        binding,
        required,
        state,
    })
}
const MAX_ATTEMPTS: u64 = 4096;
fn replay(j: &Journal, installation: Id) -> Result<Snapshot> {
    let mut s = Snapshot::default();
    while let Some(row) = j.next(s.cursor).map_err(Failure::Storage)? {
        let id = u128::from(row.sequence).to_be_bytes();
        if row.sequence > MAX_ATTEMPTS * 4
            || row.key != id
            || row.transaction != id
            || row.event != id
        {
            return Err(Failure::Invalid);
        }
        let h = decode(&row.bytes)?;
        let b = h.binding;
        if b.installation != installation {
            return Err(Failure::Invalid);
        }
        let previous = s.entries.insert(b.attempt, h);
        if let Some(old) = previous {
            if old.binding != b || old.required != h.required {
                return Err(Failure::Invalid);
            }
        }
        match (previous.map(|x| x.state), h.state) {
            (None, State::CleanupRequired) => {
                if s.entries.len() as u64 > MAX_ATTEMPTS || !s.locators.insert(b.locator) {
                    return Err(Failure::Invalid);
                }
                s.used = s
                    .used
                    .checked_add(b.reserved_bytes)
                    .ok_or(Failure::Invalid)?;
            }
            (Some(State::CleanupRequired), State::LaunchConsumed) => {}
            (Some(State::CleanupRequired | State::LaunchConsumed), State::Stopping(cause)) => {
                s.stops.insert(b.attempt, cause);
            }
            (
                Some(State::CleanupRequired | State::LaunchConsumed | State::Stopping(_)),
                State::Settled,
            ) => {
                s.used = s
                    .used
                    .checked_sub(b.reserved_bytes)
                    .ok_or(Failure::Invalid)?;
            }
            _ => return Err(Failure::Invalid),
        }
        s.cursor = row.sequence;
    }
    Ok(s)
}
impl<'a> Ledger<'a> {
    pub fn open(
        journal: &'a mut Journal,
        installation: Id,
        measured: Limit,
        headroom: u64,
        attempts: Limit,
    ) -> Result<Self> {
        let attempts = attempts.ceiling().min(MAX_ATTEMPTS);
        if installation == [0; 16] {
            return Err(Failure::Invalid);
        }
        let capacity = measured.ceiling().saturating_sub(headroom);
        replay(journal, installation)?;
        Ok(Self {
            journal,
            installation,
            capacity,
            attempts,
        })
    }
    fn snapshot(&self) -> Result<Snapshot> {
        replay(self.journal, self.installation)
    }
    pub fn available(&self) -> Result<u64> {
        Ok(self.capacity.saturating_sub(self.snapshot()?.used))
    }
    pub fn stop_cause(&self, attempt: Id) -> Result<Option<Cause>> {
        Ok(self.snapshot()?.stops.get(&attempt).copied())
    }
    pub fn unresolved(&self) -> Result<Vec<Hold>> {
        Ok(self
            .snapshot()?
            .entries
            .into_values()
            .filter(|h| h.state != State::Settled)
            .collect())
    }
    fn slot(&mut self, b: Binding, required: Controls, cursor: u64) -> Result<Slot<'_>> {
        let mut slot = Slot::new(self.journal, b, required)?;
        slot.shared = Some(cursor);
        Ok(slot)
    }
    pub fn launch(
        &mut self,
        b: Binding,
        required: Controls,
        host: &mut impl Adapter,
        gate: &Gate<'_>,
        admit: impl Fn(u64) -> bool,
    ) -> Result<Observation> {
        validate(b, required)?;
        if b.installation != self.installation {
            return Err(Failure::Invalid);
        }
        let s = self.snapshot()?;
        if s.entries.contains_key(&b.attempt) || s.locators.contains(&b.locator) {
            return Err(Failure::Occupied);
        }
        if s.entries.len() as u64 >= self.attempts
            || b.reserved_bytes > self.capacity.saturating_sub(s.used)
        {
            return Err(Failure::Capacity);
        }
        self.slot(b, required, s.cursor)?
            .dispatch(host, gate, admit)
    }
    pub fn settle(
        &mut self,
        b: Binding,
        host: &impl Adapter,
        admit: impl Fn(u64) -> bool,
    ) -> Result<()> {
        let s = self.snapshot()?;
        let h = s.entries.get(&b.attempt).ok_or(Failure::Invalid)?;
        if h.binding != b {
            return Err(Failure::Invalid);
        }
        self.slot(b, h.required, s.cursor)?.settle(host, admit)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    Cancelled,
    Timeout,
    Shutdown,
}
impl Cause {
    fn phase(self) -> u8 {
        match self {
            Self::Cancelled => 4,
            Self::Timeout => 5,
            Self::Shutdown => 6,
        }
    }
}
/// A trusted adapter must address the complete group by binding, never by PID.
/// Stop operations must be idempotent and revalidate the target at signal time.
pub trait StopAdapter: Adapter {
    fn request_stop(&mut self, binding: Binding);
    fn wait_until(&mut self, binding: Binding, deadline: std::time::Instant);
    fn terminate_tree(&mut self, binding: Binding);
}
pub struct Stop {
    pub cause: Cause,
    pub task_deadline: std::time::Instant,
    pub control_deadline: std::time::Instant,
    pub grace: std::time::Duration,
}
impl Stop {
    pub fn deadline(&self, now: std::time::Instant) -> std::time::Instant {
        let bound = self.task_deadline.min(self.control_deadline);
        if bound <= now {
            return now;
        }
        now + self.grace.min(bound.duration_since(now))
    }
}
impl Ledger<'_> {
    /// The supervisor provides live cleanup authority separately from the task.
    /// A restarted stop has no trusted remaining grace. Never extend it.
    pub fn stop(
        &mut self,
        b: Binding,
        request: Stop,
        host: &mut impl StopAdapter,
        authorized: impl Fn() -> bool,
        admit: impl Fn(u64) -> bool,
    ) -> Result<()> {
        use std::time::Instant;
        let observed = Instant::now();
        let check = || {
            if authorized() {
                Ok(())
            } else {
                Err(Failure::Gate(Error::Denied))
            }
        };
        check()?;
        let s = self.snapshot()?;
        let h = s.entries.get(&b.attempt).ok_or(Failure::Invalid)?;
        if b != h.binding || host.edition() != b.adapter_edition {
            return Err(Failure::Invalid);
        }
        if h.state == State::Settled {
            return Ok(());
        }
        let deadline = if matches!(h.state, State::Stopping(_)) {
            observed
        } else {
            let slot = self.slot(b, h.required, s.cursor)?;
            let id = u128::from(s.cursor + 1).to_be_bytes();
            match slot
                .journal
                .insert_guarded(
                    id,
                    id,
                    id,
                    &slot.record(request.cause.phase()),
                    &admit,
                    &authorized,
                )
                .map_err(Failure::Storage)?
            {
                Insertion::Inserted(_) => request.deadline(observed),
                Insertion::Replay(_) => return Err(Failure::Occupied),
            }
        };
        let live = |host: &dyn StopAdapter| {
            if host.edition() != b.adapter_edition {
                return Err(Failure::OutcomeUnknown);
            }
            match host.inspect(b) {
                Observation::AbsentAndSettled(id) if id == b => Ok(false),
                Observation::Running(id) | Observation::Blocked(id, _) if id == b => Ok(true),
                _ => Err(Failure::OutcomeUnknown),
            }
        };
        if live(host)? {
            check()?;
            host.request_stop(b);
            if Instant::now() < deadline {
                host.wait_until(b, deadline)
            }
            if live(host)? {
                if Instant::now() < deadline {
                    return Err(Failure::OutcomeUnknown);
                }
                check()?;
                host.terminate_tree(b);
            }
        }
        check()?;
        self.settle(b, host, admit)
    }
}
