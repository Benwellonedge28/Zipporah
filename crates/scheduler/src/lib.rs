#![forbid(unsafe_code)]
//! Single priority, FIFO per workspace, one dispatch per job identity.
pub mod retry;
use foundation::{cancellation::CancellationToken, limits::Limit};
use resources::{Pool, Reservation};
use std::{collections::VecDeque, time::Instant};
use storage::{Id, Insertion, Journal};

pub struct Job {
    pub id: Id,
    pub workspace: Id,
    pub bytes: u64,
    pub deadline: Instant,
    pub cancel: CancellationToken,
}
struct Lane {
    workspace: Id,
    queue: VecDeque<(u64, Job)>,
    last: u64,
}
pub struct Scheduler<'a> {
    lanes: Vec<Lane>,
    cap: usize,
    ordinal: u64,
    claims: &'a Journal,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Full,
    Stopped,
    Duplicate,
    Unavailable,
    Storage(storage::Error),
}
pub struct Dispatch<'p> {
    pub job: Job,
    pub reservation: Reservation<'p>,
    pub sequence: u64,
}

impl<'a> Scheduler<'a> {
    fn new(claims: &'a Journal, workspaces: &[Id], per_workspace: Limit) -> Result<Self, Error> {
        let cap = usize::try_from(per_workspace.ceiling()).map_err(|_| Error::Invalid)?;
        if cap == 0 || workspaces.is_empty() {
            return Err(Error::Invalid);
        }
        let mut lanes = Vec::new();
        lanes
            .try_reserve_exact(workspaces.len())
            .map_err(|_| Error::Full)?;
        for (i, &workspace) in workspaces.iter().enumerate() {
            if workspace == [0; 16] || workspaces[..i].contains(&workspace) {
                return Err(Error::Invalid);
            }
            lanes.push(Lane {
                workspace,
                queue: VecDeque::new(),
                last: 0,
            });
        }
        Ok(Self {
            lanes,
            cap,
            claims,
            ordinal: 0,
        })
    }
    /// Reconstruct turn order from a dedicated dispatch journal before accepting new work.
    pub fn restore(
        claims: &'a Journal,
        workspaces: &[Id],
        cap: Limit,
        scan: Limit,
    ) -> Result<Self, Error> {
        let mut scheduler = Self::new(claims, workspaces, cap)?;
        let mut after = 0;
        while let Some(entry) = claims.next(after).map_err(Error::Storage)? {
            scan.check(entry.sequence).map_err(|_| Error::Full)?;
            if entry.bytes.len() != 24 || entry.event != entry.key || entry.key != entry.transaction
            {
                return Err(Error::Invalid);
            }
            let lane = scheduler
                .lanes
                .iter_mut()
                .find(|l| l.workspace == entry.bytes[..16])
                .ok_or(Error::Invalid)?;
            lane.last = entry.sequence;
            after = entry.sequence;
        }
        Ok(scheduler)
    }
    pub fn enqueue(&mut self, job: Job) -> Result<(), Error> {
        if job.id == [0; 16] || job.bytes == 0 {
            return Err(Error::Invalid);
        }
        if self
            .lanes
            .iter()
            .any(|l| l.queue.iter().any(|(_, j)| j.id == job.id))
        {
            return Err(Error::Duplicate);
        }
        let lane = self
            .lanes
            .iter_mut()
            .find(|l| l.workspace == job.workspace)
            .ok_or(Error::Invalid)?;
        if lane.queue.len() >= self.cap {
            return Err(Error::Full);
        }
        lane.queue.try_reserve(1).map_err(|_| Error::Full)?;
        self.ordinal = self.ordinal.checked_add(1).ok_or(Error::Full)?;
        lane.queue.push_back((self.ordinal, job));
        Ok(())
    }
    /// The caller supplies preapproved jobs and a nonblocking storage budget.
    pub fn claim<'p>(
        &mut self,
        pool: &'p Pool,
        admit: impl FnOnce(u64) -> bool,
    ) -> Result<Option<Dispatch<'p>>, Error> {
        self.lanes
            .sort_unstable_by_key(|l| (l.last, l.queue.front().map(|entry| entry.0)));
        for lane in &mut self.lanes {
            let Some((_, job)) = lane.queue.front() else {
                continue;
            };
            if Instant::now() >= job.deadline
                || job.cancel.is_cancelled().map_err(|_| Error::Unavailable)?
            {
                lane.queue.pop_front();
                return Err(Error::Stopped);
            }
            let reservation = match pool.reserve(job.id, job.bytes) {
                Ok(r) => r,
                Err(resources::Error::Busy) => continue,
                Err(resources::Error::Invalid) => {
                    lane.queue.pop_front();
                    return Err(Error::Invalid);
                }
            };
            let mut body = [0; 24];
            body[..16].copy_from_slice(&job.workspace);
            body[16..].copy_from_slice(&job.bytes.to_be_bytes());
            let result = self
                .claims
                .insert_once(job.id, job.id, job.id, &body, admit);
            // No space means no commit. Preserve the queue position and turn.
            if matches!(result, Err(storage::Error::Space)) {
                return Err(Error::Storage(storage::Error::Space));
            }
            let (_, job) = lane.queue.pop_front().ok_or(Error::Unavailable)?;
            match result {
                Ok(Insertion::Inserted(sequence)) => {
                    lane.last = sequence;
                    return Ok(Some(Dispatch {
                        job,
                        reservation,
                        sequence,
                    }));
                }
                Ok(Insertion::Replay(_)) => return Err(Error::Duplicate),
                Err(e) => return Err(Error::Storage(e)),
            }
        }
        Ok(None)
    }
}
