//! One admitted parent, fixed-size caller-owned ledger, no durable writes.
use super::{boundaries::*, *};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt<const D: usize> {
    pub child: Node,
    pub request: Digest,
    pub demand: [u64; D],
    pub revision: u64,
    pub checkpoint: Option<NonZeroU64>,
}
pub struct Ledger<'a, const D: usize, const N: usize> {
    parent: TaskKey,
    limits: Scope<'a>,
    depth: u64,
    max_depth: u64,
    epoch: u64,
    revision: u64,
    free: [u64; D],
    slots: [Option<Receipt<D>>; N],
}
impl<'a, const D: usize, const N: usize> Ledger<'a, D, N> {
    pub fn new(
        parent: TaskKey,
        limits: Scope<'a>,
        depth: u64,
        max_depth: u64,
        epoch: u64,
        revision: u64,
        free: [u64; D],
    ) -> Result<Self, AssignmentError> {
        if D == 0 || N == 0 || epoch == 0 || revision == 0 {
            return Err(InvalidSpec);
        }
        Ok(Self {
            parent,
            limits,
            depth,
            max_depth,
            epoch,
            revision,
            free,
            slots: [None; N],
        })
    }
    pub fn reserve(
        &mut self,
        epoch: u64,
        expected: u64,
        child: Node,
        request: Digest,
        demand: [u64; D],
        op: Operation<'_>,
    ) -> Result<Receipt<D>, AssignmentError> {
        if epoch != self.epoch {
            return Err(LeaseLost);
        }
        scope(&[self.limits], op)?;
        if let Some(old) = self.slots.iter().flatten().find(|r| r.child == child) {
            return if old.request == request && old.demand == demand {
                Ok(*old)
            } else {
                Err(RevisionConflict)
            };
        }
        if expected != self.revision {
            return Err(RevisionConflict);
        }
        let slot = self
            .slots
            .iter_mut()
            .find(|v| v.is_none())
            .ok_or(BudgetUnavailable)?;
        let mut next = self.free;
        for (available, d) in next.iter_mut().zip(demand) {
            admit_child(
                self.parent,
                child,
                self.depth,
                self.max_depth,
                *available,
                d,
                self.limits,
                op,
            )?;
            *available -= d;
        }
        let revision = expected.checked_add(1).ok_or(Overflow)?;
        let receipt = Receipt {
            child,
            request,
            demand,
            revision,
            checkpoint: None,
        };
        self.free = next;
        self.revision = revision;
        *slot = Some(receipt);
        Ok(receipt)
    }
    // Caller has already established settlement and verified child evidence.
    pub fn settle(
        &mut self,
        epoch: u64,
        expected: u64,
        child: Node,
        checkpoint: NonZeroU64,
    ) -> Result<(), AssignmentError> {
        if epoch != self.epoch {
            return Err(LeaseLost);
        }
        let r = self
            .slots
            .iter_mut()
            .flatten()
            .find(|r| r.child == child)
            .ok_or(InvalidSpec)?;
        if let Some(old) = r.checkpoint {
            return if old == checkpoint {
                Ok(())
            } else {
                Err(RevisionConflict)
            };
        }
        if expected != self.revision {
            return Err(RevisionConflict);
        }
        let mut next = self.free;
        for (v, d) in next.iter_mut().zip(r.demand) {
            *v = v.checked_add(d).ok_or(Overflow)?;
        }
        self.revision = expected.checked_add(1).ok_or(Overflow)?;
        self.free = next;
        r.checkpoint = Some(checkpoint);
        Ok(())
    }
}
