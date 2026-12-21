//! Logical oracles for ZIP-STO-FIX-001 through 010. No adapter or physical IO.
//! Single-object examples use byte equality as the verifier oracle.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Corrupt,
    Conflict,
    Cancelled,
    UnknownCommit,
    Unsupported,
    RecoveryRequired,
}
#[derive(Default, Clone, Debug, PartialEq, Eq)]
struct Image {
    generation: u64,
    tombstones: BTreeMap<String, u64>,
    records: BTreeMap<String, String>,
    objects: BTreeSet<String>,
    streams: BTreeMap<String, u64>,
    receipts: BTreeMap<String, String>,
}
#[derive(Debug, PartialEq)]
enum Status {
    Committed,
    Conflicting,
    Absent,
    Unresolved,
}
impl Image {
    fn lookup(&self, id: &str, digest: &str, complete_and_fenced: bool) -> Status {
        match self.receipts.get(id) {
            Some(d) if d == digest => Status::Committed,
            Some(_) => Status::Conflicting,
            None if complete_and_fenced => Status::Absent,
            None => Status::Unresolved,
        }
    }
    // A single insert into stream e. The caller supplies a validated, immutable batch.
    fn insert(&mut self, id: &str, digest: &str, value: &str, stop: Stop) -> Result<(), Failure> {
        match self.lookup(id, digest, true) {
            Status::Committed => return Ok(()),
            Status::Conflicting => return Err(Failure::Conflict),
            Status::Absent => (),
            Status::Unresolved => unreachable!(),
        }
        if self.records.contains_key("old") || self.tombstones.contains_key("old") {
            return Err(Failure::Conflict);
        }
        if !self.objects.contains(value) {
            return Err(Failure::Corrupt);
        }
        let mut next = self.clone();
        next.records.insert("old".into(), value.into());
        next.receipts.insert(id.into(), digest.into());
        next.generation += 1;
        *next.streams.entry("e".into()).or_default() += 1;
        if stop == Stop::Cancel {
            return Err(Failure::Cancelled);
        }
        *self = next;
        if stop == Stop::Lost {
            return Err(Failure::UnknownCommit);
        }
        Ok(())
    }
    fn closed(&self) -> bool {
        self.records.values().cloned().collect::<BTreeSet<_>>() == self.objects
    }
}
#[derive(PartialEq)]
enum Stop {
    Cancel,
    Lost,
    Reply,
}
fn staged() -> Image {
    let mut i = Image::default();
    i.objects.insert("x".into());
    i
}
#[test]
fn fix_001_publication() {
    for phase in 0..4 {
        let mut i = Image::default();
        if phase >= 1 {
            i = staged()
        }
        if phase >= 2 {
            let reply = i.insert(
                "txn-a",
                "a",
                "x",
                if phase == 2 { Stop::Lost } else { Stop::Reply },
            );
            assert_eq!(
                reply,
                if phase == 2 {
                    Err(Failure::UnknownCommit)
                } else {
                    Ok(())
                }
            )
        }
        let n = usize::from(phase >= 2);
        assert_eq!(
            (
                i.objects.len(),
                i.records.len(),
                i.streams.len(),
                i.receipts.len()
            ),
            (usize::from(phase >= 1), n, n, n)
        );
    }
}
fn promote(slot: &mut Option<Vec<u8>>, verified: &[u8]) -> Result<bool, Failure> {
    match slot {
        None => {
            *slot = Some(verified.to_vec());
            Ok(true)
        }
        Some(v) if v == verified => Ok(false),
        Some(_) => Err(Failure::Corrupt),
    }
}
#[test]
fn fix_002_duplicate() {
    let mut slot = None;
    assert_eq!(promote(&mut slot, b"abc"), Ok(true));
    assert_eq!(promote(&mut slot, b"abc"), Ok(false));
    slot.as_mut().unwrap()[0] ^= 1;
    let damaged = slot.clone();
    assert_eq!(promote(&mut slot, b"abc"), Err(Failure::Corrupt));
    assert_eq!(slot, damaged);
}
#[derive(Default)]
struct Object {
    pins: u32,
    links: u32,
    deleting: bool,
}
impl Object {
    fn mark(&mut self, expired: bool) -> bool {
        if self.pins > 0 || self.links > 0 || !expired || self.deleting {
            return false;
        }
        self.deleting = true;
        true
    }
    fn link(&mut self) -> bool {
        if self.deleting {
            return false;
        }
        self.links += 1;
        true
    }
}
#[test]
fn fix_003_collection() {
    let mut x = Object::default();
    assert!(x.link());
    assert!(!x.mark(true));
    let mut y = Object::default();
    assert!(y.mark(true));
    assert!(!y.link());
    let mut z = Object::default();
    z.pins += 1;
    assert!(!z.mark(true));
    z.pins -= 1;
    assert!(!z.mark(false));
    assert!(z.mark(true));
}
#[test]
fn fix_004_tombstone() {
    let mut i = staged();
    i.tombstones.insert("old".into(), 3);
    let before = i.clone();
    let batch = i.insert("txn-a", "a", "x", Stop::Reply);
    assert_eq!(batch, Err(Failure::Conflict));
    assert_eq!(before, i);
}
#[test]
fn fix_005_replay() {
    let mut i = staged();
    let old = i.clone();
    assert_eq!(
        i.insert("txn-a", "a", "x", Stop::Lost),
        Err(Failure::UnknownCommit)
    );
    assert_eq!(i.lookup("txn-a", "a", true), Status::Committed);
    assert_eq!(i.lookup("txn-a", "b", true), Status::Conflicting);
    assert_eq!(old.lookup("txn-a", "a", false), Status::Unresolved);
    let before = i.clone();
    i.insert("txn-a", "a", "x", Stop::Reply).unwrap();
    assert_eq!(before, i);
}
fn archive() -> Image {
    let mut i = staged();
    i.insert("txn-a", "a", "x", Stop::Reply).unwrap();
    i.generation = 4;
    i.streams.insert("e".into(), 2);
    i
}
#[test]
fn fix_006_snapshot() {
    let mut live = archive();
    let pinned = live.clone();
    live.generation += 1;
    live.records.clear();
    live.records.insert("new".into(), "y".into());
    assert_eq!(pinned, archive());
    assert_ne!(live, pinned);
    let mut x = Object {
        pins: u32::from(pinned.objects.contains("x")),
        ..Default::default()
    };
    assert!(!x.mark(true));
}
fn activate(
    epoch: u64,
    image: &Image,
    authorized: bool,
    selected: bool,
) -> Result<(u64, Image, bool), Failure> {
    if !authorized {
        return Err(Failure::Unsupported);
    }
    if !image.closed() {
        return Err(Failure::Corrupt);
    }
    if !selected {
        return Err(Failure::RecoveryRequired);
    }
    Ok((
        epoch.checked_add(1).ok_or(Failure::Conflict)?,
        image.clone(),
        false,
    ))
}
#[test]
fn fix_007_restore() {
    let snapshot = archive();
    let old = (8, Image::default(), false);
    assert!(activate(8, &snapshot, false, true).is_err());
    let mut active = old.clone();
    let interrupted = activate(8, &snapshot, true, false);
    assert_eq!(interrupted, Err(Failure::RecoveryRequired));
    if let Ok(candidate) = interrupted {
        active = candidate
    }
    assert_eq!(active, old);
    let (epoch, restored, dispatch) = activate(8, &snapshot, true, true).unwrap();
    assert_eq!(epoch, 9);
    assert_eq!(restored, snapshot);
    assert!(!dispatch);
}
#[test]
fn fix_008_closure() {
    let mut i = archive();
    i.records.insert("second".into(), "y".into());
    for (objects, accepted) in [
        (vec!["x", "y"], true),
        (vec!["x"], false),
        (vec!["x", "y", "z"], false),
    ] {
        i.objects = objects.into_iter().map(String::from).collect();
        assert_eq!(activate(8, &i, true, true).is_ok(), accepted)
    }
}
#[test]
fn fix_009_cancel() {
    let mut i = staged();
    let before = i.clone();
    assert_eq!(
        i.insert("txn-a", "a", "x", Stop::Cancel),
        Err(Failure::Cancelled)
    );
    assert_eq!(before, i);
    assert_eq!(
        i.insert("txn-a", "a", "x", Stop::Lost),
        Err(Failure::UnknownCommit)
    );
    assert_ne!(before, i);
}
#[test]
fn fix_010_key_order() {
    let mut keys =
        [256u64, 1, 255].map(|n| [&1u128.to_be_bytes()[..], &n.to_be_bytes()[..]].concat());
    keys.sort();
    assert_eq!(
        keys.each_ref()
            .map(|k| u64::from_be_bytes(k[16..].try_into().unwrap())),
        [1, 255, 256]
    );
    assert_eq!(
        keys[2]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "000000000000000000000000000000010000000000000100"
    );
}
