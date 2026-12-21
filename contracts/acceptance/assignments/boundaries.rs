//! Pure decisions. All credentials, current leases and durable effects stay in their owning services.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Read,
    Write,
    Rename,
    Push,
    Draft,
}
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    pub repository: Identifier,
    pub base: Digest,
    pub paths: &'a [&'a str],
    pub effects: &'a [Effect],
    pub destination: Option<&'a str>,
    pub markdown_only: bool,
}
#[derive(Clone, Copy)]
pub struct Operation<'a> {
    pub repository: Identifier,
    pub base: Digest,
    pub effect: Effect,
    pub path: &'a str,
    pub destination: Option<&'a str>,
    pub new_path: Option<&'a str>,
}
fn path_ok(s: &str) -> bool {
    !s.contains(['\0', '\\', ':']) && s.split('/').all(|p| !matches!(p, "" | "." | ".."))
}
pub fn scope(layers: &[Scope<'_>], op: Operation<'_>) -> Result<(), AssignmentError> {
    if layers.is_empty() || op.repository.kind() != IdKind::Repository {
        return Err(ScopeDenied);
    }
    if (op.effect == Effect::Rename) != op.new_path.is_some() {
        return Err(InvalidSpec);
    }
    let remote = matches!(op.effect, Effect::Push | Effect::Draft);
    if remote != op.destination.is_some() || op.destination.is_some_and(str::is_empty) {
        return Err(ScopeDenied);
    }
    for s in layers {
        if s.repository != op.repository
            || s.base != op.base
            || !s.effects.contains(&op.effect)
            || remote && s.destination != op.destination
        {
            return Err(ScopeDenied);
        }
        if s.markdown_only && op.effect == Effect::Rename {
            return Err(ScopeDenied);
        }
        for path in std::iter::once(op.path).chain(op.new_path) {
            if !path_ok(path)
                || !s.paths.contains(&path)
                || s.markdown_only && !path.ends_with(".md")
            {
                return Err(ScopeDenied);
            }
        }
    }
    Ok(())
}
pub struct Grant<'a> {
    pub actor: Identifier,
    pub workspace: Identifier,
    pub plan: Digest,
    pub operation: Digest,
    pub reference: Digest,
    pub expiry: u64,
    pub epoch: u64,
    pub limits: Scope<'a>,
}
pub struct Claim<'a> {
    pub actor: Identifier,
    pub workspace: Identifier,
    pub plan: Digest,
    pub operation: Digest,
    pub now: u64,
    pub current_epoch: u64,
    pub target: Operation<'a>,
    pub policy: Scope<'a>,
}
pub fn authorize(g: &Grant<'_>, c: &Claim<'_>) -> Result<Digest, AssignmentError> {
    if c.actor.kind() != IdKind::Principal
        || c.workspace.kind() != IdKind::Workspace
        || c.actor != g.actor
        || c.workspace != g.workspace
        || c.plan != g.plan
        || c.operation != g.operation
        || c.now >= g.expiry
        || g.epoch != c.current_epoch
    {
        return Err(ScopeDenied);
    }
    scope(&[g.limits, c.policy], c.target)?;
    Ok(g.reference)
}

#[derive(Clone, Copy)]
pub struct Binding<'a> {
    pub requirement: &'a str,
    pub gate: &'a str,
}
pub fn requirements(
    plan: Digest,
    observed: Digest,
    bindings: &[Binding<'_>],
    available: &[&str],
) -> Result<(), AssignmentError> {
    if bindings.is_empty()
        || available
            .iter()
            .enumerate()
            .any(|(i, id)| id.is_empty() || available[..i].contains(id))
    {
        return Err(InvalidSpec);
    }
    for (i, b) in bindings.iter().enumerate() {
        if b.requirement.is_empty()
            || b.gate.is_empty()
            || bindings[..i]
                .iter()
                .any(|a| a.requirement == b.requirement && a.gate == b.gate)
        {
            return Err(InvalidSpec);
        }
    }
    if plan != observed {
        return Err(RevisionConflict);
    }
    if bindings.iter().any(|b| !available.contains(&b.gate)) {
        return Err(EvidenceIncomplete);
    }
    Ok(())
}
pub struct Child<'a> {
    pub parent: TaskKey,
    pub local: Node,
    pub depth: u64,
    pub remaining: u64,
    pub limits: Scope<'a>,
}
pub fn admit_child<'a>(
    parent: TaskKey,
    local: Node,
    depth: u64,
    max_depth: u64,
    available: u64,
    demand: u64,
    limits: Scope<'a>,
    op: Operation<'_>,
) -> Result<Child<'a>, AssignmentError> {
    scope(&[limits], op)?;
    let next = depth.checked_add(1).ok_or(Overflow)?;
    if next > max_depth || demand > available {
        return Err(BudgetUnavailable);
    }
    Ok(Child {
        parent,
        local,
        depth: next,
        remaining: demand,
        limits,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    Failed(Reason),
    Cancelled,
    Blocked(Reason),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Invalid,
    Denied,
    Unverified,
}
pub struct Reported<'a> {
    pub revision: u64,
    pub outcome: Outcome,
    pub effects: &'a [Digest],
    pub evidence: &'a [Digest],
}
pub fn decode<'a>(
    tag: &str,
    reason: Option<Reason>,
    revision: u64,
    settled: bool,
    effects: &'a [Digest],
    evidence: &'a [Digest],
) -> Result<Reported<'a>, AssignmentError> {
    let outcome = match (tag, reason) {
        ("completed", None) if settled && !evidence.is_empty() => Outcome::Completed,
        ("failed", Some(e)) if settled => Outcome::Failed(e),
        ("cancelled", None) if settled => Outcome::Cancelled,
        ("blocked", Some(e)) => Outcome::Blocked(e),
        ("completed" | "failed" | "cancelled", _) if !settled => return Err(EvidenceIncomplete),
        _ => return Err(InvalidSpec),
    };
    Ok(Reported {
        revision,
        outcome,
        effects,
        evidence,
    })
}
#[derive(Debug, PartialEq, Eq)]
pub struct Cursor {
    pub workspace: Identifier,
    pub assignment: AssignmentId,
    pub revision: u64,
    pub plan: Digest,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub cursor: Cursor,
    pub progress: Progress,
    pub unmet_gates: u64,
    pub unresolved: u64,
}
pub struct View<'a> {
    pub workspace: Identifier,
    pub assignment: AssignmentId,
    pub snapshot: Snapshot<'a>,
    pub unmet_gates: u64,
    pub unresolved: u64,
}
pub fn report(
    authorized: Identifier,
    view: &View<'_>,
    resume: Option<&Cursor>,
) -> Result<Summary, AssignmentError> {
    if authorized.kind() != IdKind::Workspace || view.workspace != authorized {
        return Err(ScopeDenied);
    }
    let cursor = Cursor {
        workspace: view.workspace,
        assignment: view.assignment,
        revision: view.snapshot.revision,
        plan: view.snapshot.plan,
    };
    if resume.is_some_and(|c| c != &cursor) {
        return Err(RevisionConflict);
    }
    Ok(Summary {
        cursor,
        progress: project(&view.snapshot)?,
        unmet_gates: view.unmet_gates,
        unresolved: view.unresolved,
    })
}

// The input port already decoded and bounded the v1 fields. Validation carries no execution authority.
pub struct Input<'a> {
    pub edition: u16,
    pub unknown_fields: bool,
    pub bytes: u64,
    pub workspace: Identifier,
    pub owner: Option<Identifier>,
    pub repository: Identifier,
    pub base: Option<Digest>,
    pub instructions: Digest,
    pub policy: Digest,
    pub requirements: Digest,
    pub spec: Digest,
    pub paths: &'a [&'a str],
    pub effects: &'a [Effect],
    pub destination: Option<&'a str>,
    pub budget: u64,
}
pub struct ValidatedSpec<'a> {
    input: Input<'a>,
    owner: Identifier,
    base: Digest,
}
pub fn validate(input: Input<'_>, bound: u64) -> Result<ValidatedSpec<'_>, AssignmentError> {
    if input.bytes > bound {
        return Err(BudgetUnavailable);
    }
    if input.edition != 1 || input.unknown_fields || input.bytes == 0 {
        return Err(InvalidSpec);
    }
    let owner = input.owner.ok_or(InvalidSpec)?;
    let base = input.base.ok_or(InvalidSpec)?;
    if owner.kind() != IdKind::Principal
        || input.repository.kind() != IdKind::Repository
        || input.workspace.kind() != IdKind::Workspace
    {
        return Err(InvalidSpec);
    }
    if input.paths.is_empty()
        || input
            .paths
            .iter()
            .enumerate()
            .any(|(i, p)| !path_ok(p) || input.paths[..i].contains(p))
        || input.effects.is_empty()
        || input
            .effects
            .iter()
            .enumerate()
            .any(|(i, e)| input.effects[..i].contains(e))
    {
        return Err(InvalidSpec);
    }
    if input
        .effects
        .iter()
        .any(|e| matches!(e, Effect::Push | Effect::Draft))
        && input.destination.is_none_or(str::is_empty)
    {
        return Err(InvalidSpec);
    }
    Ok(ValidatedSpec { input, owner, base })
}
pub struct AssignmentDraft<'a> {
    pub id: AssignmentId,
    pub owner: Identifier,
    pub base: Digest,
    pub input: Input<'a>,
    pub revision: u64,
}
pub fn create(
    spec: ValidatedSpec<'_>,
    actor: Identifier,
    id: AssignmentId,
) -> Result<AssignmentDraft<'_>, AssignmentError> {
    if actor != spec.owner {
        return Err(ScopeDenied);
    }
    Ok(AssignmentDraft {
        id,
        owner: spec.owner,
        base: spec.base,
        input: spec.input,
        revision: 1,
    })
}
// Plan input is validated by order() and requirements() before encoding.
pub fn plan_bytes(
    draft: &AssignmentDraft<'_>,
    nodes: &mut [Node],
    edges: &mut [(Node, Node)],
    out: &mut [u8],
) -> Result<usize, AssignmentError> {
    use std::io::{Cursor, Write};
    if nodes.is_empty() {
        return Err(InvalidSpec);
    }
    nodes.sort_unstable();
    edges.sort_unstable();
    if nodes.windows(2).any(|v| v[0] == v[1])
        || edges.windows(2).any(|v| v[0] == v[1])
        || edges.iter().any(|(a, b)| {
            a == b || nodes.binary_search(a).is_err() || nodes.binary_search(b).is_err()
        })
    {
        return Err(InvalidSpec);
    }
    // Reuse the output prefix as a removed-node bitmap before emitting any bytes.
    let mark = out.get_mut(..nodes.len()).ok_or(BudgetUnavailable)?;
    mark.fill(0);
    for _ in 0..nodes.len() {
        let i = nodes
            .iter()
            .enumerate()
            .position(|(i, n)| {
                mark[i] == 0
                    && edges
                        .iter()
                        .all(|(a, b)| b != n || mark[nodes.binary_search(a).unwrap()] == 1)
            })
            .ok_or(InvalidSpec)?;
        mark[i] = 1;
    }
    let mut w = Cursor::new(out);
    let mut emit = |b: &[u8]| w.write_all(b).map_err(|_| BudgetUnavailable);
    emit(b"ZIP-ASG-PLAN-v1")?;
    for id in [
        draft.id.identifier(),
        draft.owner,
        draft.input.workspace,
        draft.input.repository,
    ] {
        emit(id.as_uuid().as_bytes())?
    }
    for d in [
        draft.base,
        draft.input.instructions,
        draft.input.policy,
        draft.input.requirements,
        draft.input.spec,
    ] {
        emit(d.as_bytes())?
    }
    for n in [
        draft.revision,
        draft.input.budget,
        u64::try_from(nodes.len()).map_err(|_| Overflow)?,
    ] {
        emit(&n.to_be_bytes())?
    }
    for node in nodes {
        emit(&node.0.get().to_be_bytes())?
    }
    emit(
        &u64::try_from(edges.len())
            .map_err(|_| Overflow)?
            .to_be_bytes(),
    )?;
    for (a, b) in edges {
        emit(&a.0.get().to_be_bytes())?;
        emit(&b.0.get().to_be_bytes())?
    }
    usize::try_from(w.position()).map_err(|_| Overflow)
}

#[cfg(test)]
mod tests {
    #[test]
    fn competing_children() {
        use std::sync::Mutex;
        let parent = TaskKey {
            assignment: assignment(),
            node: node(1),
        };
        let mut ledger =
            reservations::Ledger::<2, 2>::new(parent, scope_data(), 0, 1, 7, 1, [4, 5]).unwrap();
        assert_eq!(
            ledger.reserve(7, 1, node(2), digest(2), [3, 6], operation()),
            Err(BudgetUnavailable)
        );
        let shared = Mutex::new(ledger);
        let results = std::thread::scope(|s| {
            let run = |n| {
                shared
                    .lock()
                    .unwrap()
                    .reserve(7, 1, node(n), digest(3), [4, 5], operation())
            };
            let a = s.spawn(move || run(2));
            let b = s.spawn(move || run(3));
            [a.join().unwrap(), b.join().unwrap()]
        });
        assert_eq!(
            results
                .iter()
                .filter(|r| **r == Err(RevisionConflict))
                .count(),
            1
        );
        let r = results.into_iter().find_map(Result::ok).unwrap();
        let mut l = shared.into_inner().unwrap();
        assert_eq!(
            l.reserve(7, 1, r.child, r.request, r.demand, operation()),
            Ok(r)
        );
        assert_eq!(
            l.reserve(7, 2, r.child, digest(8), r.demand, operation()),
            Err(RevisionConflict)
        );
        assert_eq!(
            l.reserve(7, 2, node(4), digest(4), [1, 0], operation()),
            Err(BudgetUnavailable)
        );
        assert_eq!(l.settle(6, 2, r.child, node(1).0), Err(LeaseLost));
        l.settle(7, 2, r.child, node(1).0).unwrap();
        l.settle(7, 2, r.child, node(1).0).unwrap();
        assert_eq!(
            l.reserve(7, 3, node(4), digest(4), [5, 5], operation()),
            Err(BudgetUnavailable)
        );
        let next = l
            .reserve(7, 3, node(4), digest(4), [4, 5], operation())
            .unwrap();
        assert_eq!(next.checkpoint, None);
        assert_eq!(
            l.reserve(7, 1, r.child, r.request, r.demand, operation())
                .unwrap()
                .checkpoint,
            Some(node(1).0)
        );
    }
    use super::*;
    const UUID: &str = "f085e513-c740-416b-d33d-26758ead6d0c";
    fn id(kind: IdKind) -> Identifier {
        Identifier::parse(kind, UUID).unwrap()
    }
    fn assignment() -> AssignmentId {
        AssignmentId::new(id(IdKind::Assignment)).unwrap()
    }
    fn node(n: u64) -> Node {
        Node(NonZeroU64::new(n).unwrap())
    }
    fn digest(n: u8) -> Digest {
        Digest::from_sha256([n; 32])
    }
    fn scope_data() -> Scope<'static> {
        Scope {
            repository: id(IdKind::Repository),
            base: digest(1),
            paths: &["docs/a.md", "docs/b.md"],
            effects: &[Effect::Read, Effect::Rename, Effect::Push],
            destination: Some("draft"),
            markdown_only: false,
        }
    }
    fn operation() -> Operation<'static> {
        Operation {
            repository: id(IdKind::Repository),
            base: digest(1),
            effect: Effect::Read,
            path: "docs/a.md",
            destination: None,
            new_path: None,
        }
    }
    fn input() -> Input<'static> {
        Input {
            edition: 1,
            unknown_fields: false,
            bytes: 100,
            workspace: id(IdKind::Workspace),
            owner: Some(id(IdKind::Principal)),
            repository: id(IdKind::Repository),
            base: Some(digest(1)),
            instructions: digest(2),
            policy: digest(3),
            requirements: digest(4),
            spec: digest(5),
            paths: &["docs/a.md"],
            effects: &[Effect::Read],
            destination: None,
            budget: 6,
        }
    }
    #[test]
    fn specification() {
        for v in [
            Input {
                edition: 2,
                ..input()
            },
            Input {
                unknown_fields: true,
                ..input()
            },
            Input {
                paths: &["../src"],
                ..input()
            },
            Input {
                effects: &[Effect::Push],
                ..input()
            },
        ] {
            assert!(matches!(validate(v, 100), Err(InvalidSpec)))
        }
        assert!(matches!(validate(input(), 99), Err(BudgetUnavailable)));
    }
    #[test]
    fn construction() {
        for v in [
            Input {
                base: None,
                ..input()
            },
            Input {
                owner: None,
                ..input()
            },
        ] {
            assert!(matches!(validate(v, 100), Err(InvalidSpec)))
        }
        assert!(matches!(
            create(
                validate(input(), 100).unwrap(),
                id(IdKind::Workspace),
                assignment()
            ),
            Err(ScopeDenied)
        ));
        let draft = create(
            validate(input(), 100).unwrap(),
            id(IdKind::Principal),
            assignment(),
        )
        .unwrap();
        assert_eq!(draft.revision, 1);
        assert_eq!(draft.base, digest(1))
    }
    #[test]
    fn paths() {
        let s = scope_data();
        let op = Operation {
            effect: Effect::Rename,
            new_path: Some("docs/b.md"),
            ..operation()
        };
        assert_eq!(scope(&[s], op), Ok(()));
        for path in [
            "src/lib.rs",
            "docs/../src/lib.rs",
            "docs-private/b.md",
            "/docs/a.md",
            "docs//b.md",
        ] {
            assert_eq!(
                scope(
                    &[s],
                    Operation {
                        new_path: Some(path),
                        ..op
                    }
                ),
                Err(ScopeDenied)
            )
        }
        assert_eq!(
            scope(
                &[
                    s,
                    Scope {
                        markdown_only: true,
                        ..s
                    }
                ],
                op
            ),
            Err(ScopeDenied)
        );
        assert_eq!(scope(&[], op), Err(ScopeDenied))
    }
    #[test]
    fn authorization() {
        let grant = Grant {
            actor: id(IdKind::Principal),
            workspace: id(IdKind::Workspace),
            plan: digest(2),
            operation: digest(3),
            reference: digest(4),
            epoch: 5,
            expiry: 7,
            limits: scope_data(),
        };
        let mut claim = Claim {
            actor: grant.actor,
            workspace: grant.workspace,
            plan: grant.plan,
            operation: grant.operation,
            now: 6,
            current_epoch: 5,
            policy: scope_data(),
            target: Operation {
                effect: Effect::Push,
                destination: Some("draft"),
                ..operation()
            },
        };
        assert_eq!(authorize(&grant, &claim), Ok(grant.reference));
        claim.current_epoch += 1;
        assert_eq!(authorize(&grant, &claim), Err(ScopeDenied));
        claim.current_epoch = 5;
        claim.now = 7;
        assert_eq!(authorize(&grant, &claim), Err(ScopeDenied));
        claim.now = 6;
        claim.target.destination = Some("main");
        assert_eq!(authorize(&grant, &claim), Err(ScopeDenied));
        claim.target.destination = Some("draft");
        claim.operation = digest(5);
        assert_eq!(authorize(&grant, &claim), Err(ScopeDenied))
    }
    #[test]
    fn bindings() {
        let b = Binding {
            requirement: "ZR-001",
            gate: "recovery",
        };
        assert_eq!(
            requirements(digest(1), digest(1), &[b], &["recovery"]),
            Ok(())
        );
        assert_eq!(
            requirements(digest(1), digest(1), &[b], &[]),
            Err(EvidenceIncomplete)
        );
        assert_eq!(
            requirements(digest(1), digest(1), &[b, b], &["recovery"]),
            Err(InvalidSpec)
        );
        assert_eq!(
            requirements(digest(1), digest(1), &[b], &["recovery", "recovery"]),
            Err(InvalidSpec)
        );
        assert_eq!(
            requirements(digest(1), digest(2), &[b], &["recovery"]),
            Err(RevisionConflict)
        )
    }
    #[test]
    fn child() {
        let p = TaskKey {
            assignment: assignment(),
            node: node(1),
        };
        let run =
            |demand, depth| admit_child(p, node(2), depth, 3, 9, demand, scope_data(), operation());
        assert!(matches!(run(10, 0), Err(BudgetUnavailable)));
        assert!(matches!(run(1, 3), Err(BudgetUnavailable)));
        let c = run(9, 2).unwrap();
        assert_eq!(c.parent, p);
        assert_eq!(c.remaining, 9);
        assert_ne!(c.local, p.node);
        assert_eq!(c.depth, 3)
    }
    #[test]
    fn rendering() {
        let w = id(IdKind::Workspace);
        let v = View {
            workspace: w,
            assignment: assignment(),
            snapshot: Snapshot {
                revision: 3,
                plan: digest(1),
                units: &[Unit::Verified],
                prefix: 1,
            },
            unmet_gates: 0,
            unresolved: 1,
        };
        let wrong =
            Identifier::parse(IdKind::Workspace, "00000000-0000-0000-0000-000000000001").unwrap();
        assert_eq!(report(wrong, &v, None), Err(ScopeDenied));
        let first = report(w, &v, None).unwrap();
        assert_eq!(report(w, &v, Some(&first.cursor)).unwrap(), first);
        let old = Cursor {
            revision: 2,
            ..first.cursor
        };
        assert_eq!(report(w, &v, Some(&old)), Err(RevisionConflict));
    }
    #[test]
    fn outcomes() {
        let retained = [digest(5)];
        assert!(matches!(
            decode("future", None, 9, true, &[], &[]),
            Err(InvalidSpec)
        ));
        assert!(matches!(
            decode("completed", None, 9, true, &[], &[]),
            Err(InvalidSpec)
        ));
        assert!(matches!(
            decode("cancelled", None, 9, false, &retained, &[]),
            Err(EvidenceIncomplete)
        ));
        let r = decode("cancelled", None, 9, true, &retained, &[]).unwrap();
        assert_eq!(r.effects, retained);
        assert_eq!(r.outcome, Outcome::Cancelled)
    }
    #[test]
    fn plan() {
        let draft = create(
            validate(input(), 100).unwrap(),
            id(IdKind::Principal),
            assignment(),
        )
        .unwrap();
        let [a, b, c] = [1, 2, 3].map(node);
        let mut first = [0; 512];
        let mut second = [0; 512];
        let len = plan_bytes(&draft, &mut [a, b, c], &mut [(a, c), (b, c)], &mut first).unwrap();
        let n = plan_bytes(&draft, &mut [c, b, a], &mut [(b, c), (a, c)], &mut second).unwrap();
        assert_eq!(len, n);
        assert_eq!(first, second);
        assert_eq!(sha(&first[..len]), sha(&second[..n]));
        assert_eq!(
            plan_bytes(&draft, &mut [a, b, c], &mut [(a, b), (b, a)], &mut [0; 512]),
            Err(InvalidSpec)
        );
        plan_bytes(&draft, &mut [a, b, c], &mut [(a, b), (b, c)], &mut second).unwrap();
        assert_ne!(first, second);
        assert_ne!(sha(&first[..len]), sha(&second[..n]));
        assert_eq!(
            plan_bytes(&draft, &mut [a, b], &mut [(a, b)], &mut [0; 8]),
            Err(BudgetUnavailable)
        )
    }
}
