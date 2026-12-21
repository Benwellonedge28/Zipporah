//! One authority, task, membership and manifest. Tokens stand for verified bindings.
use super::{Database, Durability, Path, ReadableDatabase, ReadableTable, Result, TABLE};
use std::{
    io::{Read, Write},
    sync::Barrier,
    thread,
};

#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Partitioned,
    LeaseLost,
    Expired,
    Invalid,
    Accepted(u64),
    Fenced(u64),
    Conflict,
    Blocked,
    Limit,
}
use Reply::*;
#[derive(Clone, Copy)]
struct Offer {
    worker: u64,
    epoch: u64,
    now: u64,
    manifest: u64,
    receipt: u64,
}
const GOOD: Offer = Offer {
    worker: 11,
    epoch: 6,
    now: 49,
    manifest: 99,
    receipt: 31,
};
enum Operation {
    Fence(u64),
    Submit(Offer),
}

fn seed(db: &Database, epoch: u64) -> Result<()> {
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    {
        let mut t = tx.open_table(TABLE)?;
        for (k, v) in [
            ("worker", 11),
            ("epoch", epoch),
            ("expiry", 50),
            ("manifest", 99),
            ("revision", 7),
            ("receipt", 0),
            ("conflict", 0),
            ("hold", 1),
        ] {
            t.insert(k, v)?;
        }
    }
    tx.commit()?;
    Ok(())
}
fn apply(db: &Database, owner_online: bool, reachable: bool, op: Operation) -> Result<Reply> {
    if !owner_online {
        return Ok(Partitioned);
    }
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    let answer;
    {
        let mut t = tx.open_table(TABLE)?;
        let field =
            |key: &str| -> Result<u64> { Ok(t.get(key)?.ok_or("incomplete owner row")?.value()) };
        let epoch = field("epoch")?;
        let rev = field("revision")?;
        let old = field("receipt")?;
        if field("conflict")? != 0 {
            return Ok(Blocked);
        }
        let Some(next) = rev.checked_add(1) else {
            return Ok(Limit);
        };
        match op {
            Operation::Fence(expected) => {
                if epoch != expected {
                    return Ok(LeaseLost);
                }
                if old != 0 || field("worker")? == 0 {
                    return Ok(Blocked);
                }
                let Some(fence) = epoch.checked_add(1) else {
                    return Ok(Limit);
                };
                t.insert("worker", 0)?;
                t.insert("epoch", fence)?;
                answer = Fenced(fence);
            }
            Operation::Submit(o) => {
                if !reachable {
                    return Ok(Partitioned);
                }
                if o.worker == 0 || o.worker != field("worker")? || o.epoch != epoch {
                    return Ok(LeaseLost);
                }
                if o.now >= field("expiry")? {
                    return Ok(Expired);
                }
                if o.manifest != field("manifest")? || o.receipt == 0 {
                    return Ok(Invalid);
                }
                if old == o.receipt {
                    return Ok(Accepted(rev));
                }
                if old != 0 {
                    t.insert("conflict", o.receipt)?;
                    answer = Conflict;
                } else {
                    t.insert("receipt", o.receipt)?;
                    answer = Accepted(next);
                }
            }
        }
        t.insert("revision", next)?;
    }
    tx.commit()?;
    Ok(answer)
}
fn check(db: &Database, expected: [u64; 5]) -> Result<()> {
    let tx = db.begin_read()?;
    for (key, v) in ["revision", "epoch", "worker", "receipt", "conflict"]
        .into_iter()
        .zip(expected)
    {
        assert_eq!(super::read(&tx, key)?, Some(v), "{key}");
    }
    assert_eq!(super::read(&tx, "hold")?, Some(1));
    Ok(())
}
pub(super) fn run(root: &Path) -> Result<()> {
    use Operation::*;
    let path = root.join("owner");
    let db = Database::create(&path)?;
    seed(&db, 6)?;
    for (o, want) in [
        (Offer { worker: 12, ..GOOD }, LeaseLost),
        (Offer { epoch: 5, ..GOOD }, LeaseLost),
        (Offer { now: 50, ..GOOD }, Expired),
        (
            Offer {
                manifest: 100,
                ..GOOD
            },
            Invalid,
        ),
        (Offer { receipt: 0, ..GOOD }, Invalid),
    ] {
        assert_eq!(apply(&db, true, true, Submit(o))?, want);
    }
    assert_eq!(apply(&db, true, false, Submit(GOOD))?, Partitioned);
    assert_eq!(apply(&db, false, false, Fence(6))?, Partitioned);
    check(&db, [7, 6, 11, 0, 0])?;
    // Deliver a receipt over a pipe. Disconnect before the acknowledgement.
    let (mut incoming, mut client) = std::io::pipe()?;
    let (listener, mut server) = std::io::pipe()?;
    drop(listener);
    client.write_all(&GOOD.receipt.to_be_bytes())?;
    drop(client);
    let mut wire = [0; 8];
    incoming.read_exact(&mut wire)?;
    let offer = Offer {
        receipt: u64::from_be_bytes(wire),
        ..GOOD
    };
    let Accepted(revision) = apply(&db, true, true, Submit(offer))? else {
        panic!("commit failed")
    };
    assert_eq!(revision, 8);
    assert_eq!(
        server
            .write_all(&revision.to_be_bytes())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::BrokenPipe
    );
    drop(db);
    let db = Database::open(&path)?;
    assert_eq!(apply(&db, true, true, Submit(GOOD))?, Accepted(8));
    check(&db, [8, 6, 11, 31, 0])?;
    assert_eq!(
        apply(
            &db,
            true,
            true,
            Submit(Offer {
                receipt: 32,
                ..GOOD
            })
        )?,
        Conflict
    );
    drop(db);
    let db = Database::open(&path)?;
    assert_eq!(apply(&db, true, true, Submit(GOOD))?, Blocked);
    assert_eq!(apply(&db, true, true, Fence(6))?, Blocked);
    check(&db, [9, 6, 11, 31, 32])?;
    println!("lost acknowledgement, replay and durable conflict passed");
    seed(&db, u64::MAX)?;
    assert_eq!(apply(&db, true, false, Fence(u64::MAX))?, Limit);
    check(&db, [7, u64::MAX, 11, 0, 0])?;
    seed(&db, 2)?;
    assert_eq!(apply(&db, true, false, Fence(2))?, Fenced(3));
    assert_eq!(
        apply(&db, true, true, Submit(Offer { epoch: 2, ..GOOD }))?,
        LeaseLost
    );
    assert_eq!(
        apply(&db, true, true, Submit(Offer { epoch: 3, ..GOOD }))?,
        LeaseLost
    );
    check(&db, [8, 3, 0, 0, 0])?;
    println!("partition, healed stale worker, unassigned epoch and overflow passed");
    for _ in 0..64 {
        seed(&db, 6)?;
        let gate = Barrier::new(2);
        let (submit, fence) = thread::scope(|scope| {
            let peer = scope.spawn(|| {
                gate.wait();
                apply(&db, true, false, Fence(6)).unwrap()
            });
            gate.wait();
            (
                apply(&db, true, true, Submit(GOOD)).unwrap(),
                peer.join().unwrap(),
            )
        });
        match (submit, fence) {
            (Accepted(8), Blocked) => check(&db, [8, 6, 11, 31, 0])?,
            (LeaseLost, Fenced(7)) => check(&db, [8, 7, 0, 0, 0])?,
            other => panic!("incompatible decisions {other:?}"),
        }
    }
    println!("64 competing fence and acceptance transactions passed");
    for _ in 0..64 {
        seed(&db, 6)?;
        let gate = Barrier::new(2);
        let contend = || {
            gate.wait();
            apply(&db, true, false, Fence(6)).unwrap()
        };
        let pair = thread::scope(|s| {
            let other = s.spawn(contend);
            (contend(), other.join().unwrap())
        });
        assert!(matches!(
            pair,
            (Fenced(7), LeaseLost) | (LeaseLost, Fenced(7))
        ));
        check(&db, [8, 7, 0, 0, 0])?;
    }
    println!("64 simultaneous fence requests advanced the epoch once per race");
    Ok(())
}
