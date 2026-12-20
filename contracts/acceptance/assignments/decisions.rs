//! Executable contracts for pure assignment decisions. No storage or authority is acquired here.
#![forbid(unsafe_code)]
pub mod boundaries;
use foundation::prelude::{Digest, IdKind, Identifier};
use std::num::NonZeroU64;
// Only the variants needed by these examples are reproduced from the owner.
#[derive(Debug, PartialEq, Eq)]
pub enum AssignmentError {
    InvalidSpec,
    ScopeDenied,
    RevisionConflict,
    LeaseLost,
    CorruptCheckpoint,
    BudgetUnavailable,
    Overflow,
    EvidenceIncomplete,
}
use AssignmentError::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssignmentId(Identifier);
impl AssignmentId {
    pub fn new(id: Identifier) -> Result<Self, AssignmentError> {
        if id.kind() != IdKind::Assignment {
            return Err(InvalidSpec);
        }
        Ok(Self(id))
    }
    pub fn parse(kind: IdKind, text: &str) -> Result<Self, AssignmentError> {
        if kind != IdKind::Assignment {
            return Err(InvalidSpec);
        }
        Self::new(Identifier::parse(kind, text).map_err(|_| InvalidSpec)?)
    }
    pub fn write(&self, out: &mut [u8; 36]) {
        self.0.as_uuid().hyphenated().encode_lower(out);
    }
    pub fn identifier(self) -> Identifier {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Node(pub NonZeroU64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeState {
    Pending,
    Running,
    Blocked,
    Failed,
    Verified,
}
pub struct Graph<'a> {
    pub nodes: &'a [(Node, NodeState)],
    pub edges: &'a [(Node, Node)],
}
pub struct Order<'a> {
    pub sorted: &'a [Node],
    pub ready: &'a [Node],
}
pub fn order<'a>(
    g: Graph<'_>,
    work: &'a mut [Node],
    ready: &'a mut [Node],
) -> Result<Order<'a>, AssignmentError> {
    let n = g.nodes.len();
    if work.len() < n || ready.len() < n {
        return Err(BudgetUnavailable);
    }
    if n == 0 {
        return Err(InvalidSpec);
    }
    for (i, (id, _)) in g.nodes.iter().enumerate() {
        if g.nodes[..i].iter().any(|(a, _)| a == id) {
            return Err(InvalidSpec);
        }
    }
    let state = |id: Node| g.nodes.iter().find(|(k, _)| *k == id).map(|(_, s)| *s);
    for (i, &(a, b)) in g.edges.iter().enumerate() {
        if a == b || state(a).is_none() || state(b).is_none() || g.edges[..i].contains(&(a, b)) {
            return Err(InvalidSpec);
        }
    }
    let mut count = 0;
    for i in 0..n {
        let candidate = g
            .nodes
            .iter()
            .map(|&(id, _)| id)
            .filter(|id| !work[..i].contains(id))
            .filter(|id| {
                g.edges
                    .iter()
                    .all(|(from, to)| to != id || work[..i].contains(from))
            })
            .min()
            .ok_or(InvalidSpec)?;
        work[i] = candidate;
        if state(candidate) == Some(NodeState::Pending)
            && g.edges
                .iter()
                .all(|&(a, b)| b != candidate || state(a) == Some(NodeState::Verified))
        {
            ready[count] = candidate;
            count += 1;
        }
    }
    Ok(Order {
        sorted: &work[..n],
        ready: &ready[..count],
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unit {
    Pending,
    Staged,
    Blocked,
    Verified,
}
pub struct Snapshot<'a> {
    pub revision: u64,
    pub plan: Digest,
    pub units: &'a [Unit],
    pub prefix: u64,
}
#[derive(Debug, Eq, PartialEq)]
pub struct Progress {
    pub revision: u64,
    pub plan: Digest,
    pub verified: u64,
    pub staged: u64,
    pub blocked: u64,
    pub pending: u64,
    pub next: Option<u64>,
}
pub fn project(v: &Snapshot<'_>) -> Result<Progress, AssignmentError> {
    let total = u64::try_from(v.units.len()).map_err(|_| Overflow)?;
    if v.prefix > total {
        return Err(CorruptCheckpoint);
    }
    let mut p = Progress {
        revision: v.revision,
        plan: v.plan,
        verified: 0,
        staged: 0,
        blocked: 0,
        pending: 0,
        next: None,
    };
    for (i, u) in v.units.iter().enumerate() {
        if (*u == Unit::Verified) != ((i as u64) < v.prefix) {
            return Err(CorruptCheckpoint);
        }
        match u {
            Unit::Pending => p.pending += 1,
            Unit::Blocked => p.blocked += 1,
            Unit::Verified => p.verified += 1,
            Unit::Staged => p.staged += 1,
        }
    }
    if v.prefix < total {
        p.next = Some(v.prefix.checked_add(1).ok_or(Overflow)?)
    }
    Ok(p)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskKey {
    pub assignment: AssignmentId,
    pub node: Node,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub task: TaskKey,
    pub revision: u64,
    pub epoch: NonZeroU64,
    pub expires: u64,
    pub state: NodeState,
}
pub fn finish(
    current: Attempt,
    key: TaskKey,
    epoch: NonZeroU64,
    revision: u64,
    now: u64,
    proof: bool,
) -> Result<Attempt, AssignmentError> {
    if current.task != key {
        return Err(InvalidSpec);
    }
    if current.epoch != epoch || now >= current.expires {
        return Err(LeaseLost);
    }
    if current.revision != revision || current.state != NodeState::Running {
        return Err(RevisionConflict);
    }
    if !proof {
        return Err(EvidenceIncomplete);
    }
    Ok(Attempt {
        revision: revision.checked_add(1).ok_or(Overflow)?,
        state: NodeState::Verified,
        ..current
    })
}
#[derive(Clone, Copy)]
pub struct Gate<'a> {
    pub id: &'a str,
    pub revision: u64,
    pub plan: Digest,
    pub verified: bool,
}
pub fn reached(
    required: &[&str],
    observed: &[Gate<'_>],
    revision: u64,
    plan: Digest,
) -> Result<bool, AssignmentError> {
    if required.is_empty() {
        return Err(InvalidSpec);
    }
    for (i, id) in required.iter().enumerate() {
        if id.is_empty() || required[..i].contains(id) {
            return Err(InvalidSpec);
        }
    }
    for (i, g) in observed.iter().enumerate() {
        if g.id.is_empty() || observed[..i].iter().any(|v| v.id == g.id) {
            return Err(InvalidSpec);
        }
    }
    Ok(required.iter().all(|id| {
        observed
            .iter()
            .any(|g| g.id == *id && g.revision == revision && g.plan == plan && g.verified)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "f085e513-c740-416b-d33d-26758ead6d0c";
    fn nz(n: u64) -> NonZeroU64 {
        NonZeroU64::new(n).unwrap()
    }
    #[test]
    fn identifier() {
        let a = AssignmentId::parse(IdKind::Assignment, ID).unwrap();
        let mut buf = [0; 36];
        a.write(&mut buf);
        assert_eq!(&buf, ID.as_bytes());
        let w = Identifier::parse(IdKind::Workspace, ID).unwrap();
        assert_eq!(AssignmentId::new(w), Err(InvalidSpec));
        assert_eq!(AssignmentId::parse(IdKind::Workspace, ID), Err(InvalidSpec));
        assert_eq!(
            AssignmentId::parse(IdKind::Assignment, "00000000-0000-0000-0000-000000000000"),
            Err(InvalidSpec)
        );
        assert_eq!(AssignmentId::new(a.identifier()), Ok(a))
    }
    #[test]
    fn dependency() {
        use NodeState::*;
        let [a, b, c] = [1, 2, 3].map(|i| Node(nz(i)));
        let mut w = [a; 3];
        let mut r = w;
        let edges = [(a, c), (b, c)];
        for order_in in [
            [a, b, c],
            [b, a, c],
            [c, b, a],
            [b, c, a],
            [c, a, b],
            [a, c, b],
        ] {
            let nodes = order_in.map(|k| (k, Pending));
            let o = order(
                Graph {
                    nodes: &nodes,
                    edges: &edges,
                },
                &mut w,
                &mut r,
            )
            .unwrap();
            assert_eq!(o.sorted, &[a, b, c]);
            assert_eq!(o.ready, &[a, b])
        }
        for s in [Failed, Blocked, Running, Verified] {
            let nodes = [(a, Verified), (b, s), (c, Pending)];
            let o = order(
                Graph {
                    nodes: &nodes,
                    edges: &edges,
                },
                &mut w,
                &mut r,
            )
            .unwrap();
            assert_eq!(
                o.ready,
                if s == Verified {
                    std::slice::from_ref(&c)
                } else {
                    &[][..]
                }
            );
        }
        let nodes = [(a, Pending), (b, Pending)];
        for bad in [
            [(a, b), (b, a)],
            [(a, b), (a, c)],
            [(a, b), (a, b)],
            [(a, b), (a, a)],
        ] {
            assert!(matches!(
                order(
                    Graph {
                        nodes: &nodes,
                        edges: &bad
                    },
                    &mut w,
                    &mut r
                ),
                Err(InvalidSpec)
            ))
        }
        assert!(matches!(
            order(
                Graph {
                    nodes: &nodes,
                    edges: &[]
                },
                &mut w[..1],
                &mut r
            ),
            Err(BudgetUnavailable)
        ));
    }
    #[test]
    fn progress() {
        use std::sync::{Arc, Barrier, RwLock};
        use Unit::*;
        let plan = Digest::from_sha256([1; 32]);
        let old = Snapshot {
            revision: 9,
            plan,
            units: &[Verified, Staged, Blocked, Pending],
            prefix: 1,
        };
        let newer = Snapshot {
            revision: 10,
            plan,
            units: &[Verified, Verified, Blocked, Pending],
            prefix: 2,
        };
        let slot = RwLock::new(Arc::new(old));
        let b = Barrier::new(2);
        std::thread::scope(|s| {
            let reader = s.spawn(|| {
                let pinned = slot.read().unwrap().clone();
                b.wait();
                b.wait();
                project(&pinned).unwrap()
            });
            b.wait();
            *slot.write().unwrap() = Arc::new(newer);
            b.wait();
            assert_eq!(
                reader.join().unwrap(),
                Progress {
                    revision: 9,
                    plan,
                    verified: 1,
                    staged: 1,
                    blocked: 1,
                    pending: 1,
                    next: Some(2)
                }
            );
        });
        let current = slot.read().unwrap();
        assert_eq!(project(&current).unwrap().next, Some(3));
        assert_eq!(
            project(&Snapshot {
                units: &[Staged, Verified],
                prefix: 1,
                revision: 2,
                plan
            }),
            Err(CorruptCheckpoint)
        );
        assert_eq!(
            project(&Snapshot {
                units: &[Verified],
                prefix: 1,
                revision: 3,
                plan
            })
            .unwrap()
            .next,
            None
        );
    }
    #[test]
    fn task() {
        let key = TaskKey {
            assignment: AssignmentId::parse(IdKind::Assignment, ID).unwrap(),
            node: Node(nz(3)),
        };
        let current = Attempt {
            task: key,
            revision: 8,
            epoch: nz(2),
            expires: 12,
            state: NodeState::Running,
        };
        assert_eq!(finish(current, key, nz(1), 7, 11, true), Err(LeaseLost));
        assert_eq!(finish(current, key, nz(2), 8, 12, true), Err(LeaseLost));
        assert_eq!(
            finish(current, key, nz(2), 7, 11, true),
            Err(RevisionConflict)
        );
        assert_eq!(
            finish(current, key, nz(2), 8, 11, false),
            Err(EvidenceIncomplete)
        );
        let next = finish(current, key, nz(2), 8, 11, true).unwrap();
        assert_eq!(next.state, NodeState::Verified);
        assert_eq!(next.revision, 9);
        assert_eq!(finish(next, key, nz(2), 8, 11, true), Err(RevisionConflict));
        assert_eq!(
            finish(
                Attempt {
                    revision: u64::MAX,
                    ..current
                },
                key,
                nz(2),
                u64::MAX,
                11,
                true
            ),
            Err(Overflow)
        );
    }
    #[test]
    fn milestone() {
        let plan = Digest::from_sha256([1; 32]);
        let g = Gate {
            id: "check",
            revision: 2,
            plan,
            verified: true,
        };
        assert_eq!(reached(&["check"], &[g], 2, plan), Ok(true));
        assert_eq!(reached(&["check", "review"], &[g], 2, plan), Ok(false));
        assert_eq!(reached(&["check"], &[g], 3, plan), Ok(false));
        assert_eq!(
            reached(&["check"], &[g], 2, Digest::from_sha256([2; 32])),
            Ok(false)
        );
        assert_eq!(
            reached(
                &["check"],
                &[Gate {
                    verified: false,
                    ..g
                }],
                2,
                plan
            ),
            Ok(false)
        );
        assert_eq!(reached(&[], &[], 2, plan), Err(InvalidSpec));
        assert_eq!(reached(&["check"], &[g, g], 2, plan), Err(InvalidSpec))
    }
}
pub mod intake;
#[cfg(test)]
fn sha(data: &[u8]) -> Digest {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut p = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(data).unwrap();
    let output = p.wait_with_output().unwrap();
    assert!(output.status.success());
    let s = std::str::from_utf8(&output.stdout).unwrap();
    Digest::from_sha256(std::array::from_fn(|i| {
        u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap()
    }))
}
pub mod reservations;
pub mod prelude {
    pub use super::{
        boundaries::{Summary, ValidatedSpec},
        AssignmentError, AssignmentId, Progress,
    };
    use super::{Digest, Identifier};
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum AssignmentState {
        Submitted,
        Validated,
        AwaitingApproval,
        Authorized,
        Planned,
        Scheduled,
        Executing,
        Verifying,
        Paused,
        Blocked,
        Recovering,
        Completed,
        Failed,
        Cancelled,
    }
    pub struct TransitionCommand {
        pub id: [u8; 16],
        pub expected_revision: u64,
        pub action: Action,
    }

    pub enum Action {
        Validate,
        Authorize { grant: Digest },
        Plan { plan: Digest },
        Queue,
        Start,
        Verify,
        Accept,
        Pause,
        Resume,
        Cancel,
        Revoke,
        Fail { evidence: Digest },
        RequireReconciliation { evidence: Digest },
        FinishRecovery { evidence: Digest },
    }

    pub struct TransitionReceipt {
        pub id: [u8; 16],
        pub previous: AssignmentState,
        pub current: AssignmentState,
        pub revision: u64,
    }

    pub trait AssignmentTransitions: Send + Sync {
        fn transition(
            &self,
            assignment: Identifier,
            command: TransitionCommand,
        ) -> Result<TransitionReceipt, AssignmentError>;
    }
}
