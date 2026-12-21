//! Single fixed root, stream, job, attempt and consumer. Keys model trusted journal rows.
use super::{point, Database, Durability, Path, ReadableDatabase, ReadableTable, Result, TABLE};
use std::{
    env, fs,
    io::{BufRead, BufReader},
    process::{Command, Stdio},
};

struct Journals {
    runtime: Database,
    resources: Database,
    scheduler: Database,
    consumer: Database,
}
fn write(db: &Database, entries: &[(&str, u64)], at: &str, phase: &str) -> Result<()> {
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    {
        let mut t = tx.open_table(TABLE)?;
        for &(k, v) in entries {
            t.insert(k, v)?;
        }
    }
    point(at, &format!("before_{phase}"))?;
    tx.commit()?;
    point(at, &format!("after_{phase}"))
}
fn get(db: &Database, key: &str) -> Result<u64> {
    let tx = db.begin_read()?;
    let t = tx.open_table(TABLE)?;
    let value = t.get(key)?.ok_or("missing journal field")?.value();
    Ok(value)
}
const ATTEMPT: u64 = 41;
const EPOCH: u64 = 2;
const DIGEST: u64 = 77; // opaque fixture token for an already verified envelope
impl Journals {
    fn open(dir: &Path) -> Result<Self> {
        Ok(Self {
            runtime: Database::open(dir.join("runtime"))?,
            resources: Database::open(dir.join("resources"))?,
            scheduler: Database::open(dir.join("scheduler"))?,
            consumer: Database::open(dir.join("consumer"))?,
        })
    }
    fn seed(&self) -> Result<()> {
        write(
            &self.runtime,
            &[
                ("attempt", ATTEMPT),
                ("epoch", 1),
                ("absent", 0),
                ("metered", 0),
            ],
            "",
            "seed",
        )?;
        write(
            &self.resources,
            &[("held", 8), ("free", 0), ("receipt", 0)],
            "",
            "seed",
        )?;
        write(
            &self.scheduler,
            &[
                ("claim", EPOCH),
                ("recovering", 1),
                ("sequence", 0),
                ("event", 0),
            ],
            "",
            "seed",
        )?;
        write(
            &self.consumer,
            &[("cursor", 0), ("count", 0), ("marker", 0)],
            "",
            "seed",
        )
    }
    fn proof(&self, attempt: u64, epoch: u64, absent: u64, metered: u64) -> Result<()> {
        write(
            &self.runtime,
            &[
                ("attempt", attempt),
                ("epoch", epoch),
                ("absent", absent),
                ("metered", metered),
            ],
            "",
            "proof",
        )
    }
    // One recovery owner. No concurrent writers in this rehearsal.
    fn recover(&self, at: &str) -> Result<bool> {
        if get(&self.scheduler, "claim")? != EPOCH
            || get(&self.runtime, "attempt")? != ATTEMPT
            || get(&self.runtime, "epoch")? != EPOCH
            || get(&self.runtime, "absent")? != 1
            || get(&self.runtime, "metered")? != 1
        {
            return Ok(false);
        }
        let r = &self.resources;
        match get(r, "receipt")? {
            0 => {
                let free = get(r, "free")?
                    .checked_add(get(r, "held")?)
                    .ok_or("overflow")?;
                if free != 8 || get(r, "held")? != 8 {
                    return Err("invalid hold".into());
                }
                write(
                    r,
                    &[("held", 0), ("free", free), ("receipt", ATTEMPT)],
                    at,
                    "release",
                )?;
            }
            ATTEMPT if get(r, "held")? == 0 && get(r, "free")? == 8 => (),
            _ => return Err("unverified settlement".into()),
        }
        let s = &self.scheduler;
        if get(s, "recovering")? == 1 {
            let seq = get(s, "sequence")?
                .checked_add(1)
                .ok_or("sequence overflow")?;
            write(
                s,
                &[("recovering", 0), ("sequence", seq), ("event", DIGEST)],
                at,
                "outbox",
            )?;
        }
        self.deliver(get(s, "sequence")?, get(s, "event")?, at)
    }
    fn deliver(&self, seq: u64, digest: u64, at: &str) -> Result<bool> {
        let c = &self.consumer;
        let cursor = get(c, "cursor")?;
        if cursor == seq && cursor != 0 && get(c, "marker")? == digest {
            return Ok(false);
        }
        if cursor != 0 || seq != 1 || digest != DIGEST || get(c, "marker")? != 0 {
            return Err("delivery conflict".into());
        }
        let count = get(c, "count")?
            .checked_add(1)
            .ok_or("projection overflow")?;
        write(
            c,
            &[("count", count), ("marker", digest), ("cursor", seq)],
            at,
            "projection",
        )?;
        Ok(true)
    }
    fn check(&self, step: u64) -> Result<()> {
        let released = u64::from(step >= 1);
        let published = u64::from(step >= 2);
        let processed = u64::from(step >= 3);
        for (db, rows) in [
            (
                &self.resources,
                [
                    ("held", 8 - 8 * released),
                    ("free", 8 * released),
                    ("receipt", ATTEMPT * released),
                ],
            ),
            (
                &self.scheduler,
                [
                    ("recovering", 1 - published),
                    ("sequence", published),
                    ("event", DIGEST * published),
                ],
            ),
            (
                &self.consumer,
                [
                    ("cursor", processed),
                    ("count", processed),
                    ("marker", DIGEST * processed),
                ],
            ),
        ] {
            for (k, v) in rows {
                assert_eq!(get(db, k)?, v, "{k}");
            }
        }
        Ok(())
    }
}
pub(super) fn child(dir: &Path, at: &str) -> Result<()> {
    Journals::open(dir)?.recover(at)?;
    Err("missed crash boundary".into())
}
pub(super) fn run(root: &Path) -> Result<()> {
    for (at, step) in [
        ("before_release", 0),
        ("after_release", 1),
        ("before_outbox", 1),
        ("after_outbox", 2),
        ("before_projection", 2),
        ("after_projection", 3),
    ] {
        let dir = root.join(at);
        fs::create_dir(&dir)?;
        for name in ["resources", "scheduler", "consumer"] {
            drop(Database::create(dir.join(name))?);
        }
        assert!(Journals::open(&dir).is_err());
        assert!(!dir.join("runtime").exists());
        drop(Database::create(dir.join("runtime"))?);
        let j = Journals::open(&dir)?;
        j.seed()?;
        for args in [(40, 2, 1, 1), (41, 1, 1, 1), (41, 2, 0, 1), (41, 2, 1, 0)] {
            j.proof(args.0, args.1, args.2, args.3)?;
            assert!(!j.recover("")?);
            j.check(0)?;
        }
        j.proof(ATTEMPT, EPOCH, 1, 1)?;
        write(&j.scheduler, &[("claim", 1)], "", "inject")?;
        assert!(!j.recover("")?);
        j.check(0)?;
        write(&j.scheduler, &[("claim", EPOCH)], "", "restore")?;
        write(&j.resources, &[("receipt", ATTEMPT + 1)], "", "inject")?;
        assert!(j.recover("").is_err());
        assert_eq!(get(&j.resources, "receipt")?, ATTEMPT + 1);
        write(&j.resources, &[("receipt", 0)], "", "restore")?;
        j.check(0)?;
        drop(j);
        let mut p = Command::new(env::current_exe()?)
            .arg(&dir)
            .arg(format!("journal-{at}"))
            .stdout(Stdio::piped())
            .spawn()?;
        let mut line = String::new();
        BufReader::new(p.stdout.take().unwrap()).read_line(&mut line)?;
        let killed = p.kill();
        let status = p.wait()?;
        killed?;
        assert!(!status.success());
        assert_eq!(line.trim(), at);
        let j = Journals::open(&dir)?;
        j.check(step)?;
        assert_eq!(j.recover("")?, step < 3);
        assert!(!j.recover("")?);
        assert!(j.deliver(1, DIGEST + 1, "").is_err());
        assert!(j.deliver(3, DIGEST, "").is_err());
        drop(j);
        Journals::open(&dir)?.check(3)?;
        println!("{at} verified hold, outbox and projection replay");
    }
    Ok(())
}
