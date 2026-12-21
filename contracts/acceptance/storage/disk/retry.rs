//! One synthetic job, trusted clock domain 9, reconciled transient failure.
use super::{point, Database, Durability, ReadableDatabase, ReadableTable, Result, TABLE};
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
};

fn update(dir: &Path, phase: &str, clock: Option<u64>, now: u64, live: bool) -> Result<bool> {
    // Cooperating coordinators serialize redb opens, including crash repair.
    let guard = File::open(dir.join("lock"))?;
    guard.lock()?;
    let db = Database::open(dir.join("retry"))?;
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    {
        let mut t = tx.open_table(TABLE)?;
        let read = |key: &str| -> Result<u64> { Ok(t.get(key)?.ok_or("missing field")?.value()) };
        let rev = read("revision")?;
        let deadline = read("deadline")?;
        if !live || clock != Some(read("domain")?) || now >= deadline || now < read("origin")? {
            return Ok(false);
        }
        let count = read("charged")?;
        if count >= read("cap")? {
            return Ok(false);
        }
        if phase.starts_with("retry-") {
            if rev != 7 || read("settled")? != 1 || read("effect_absent")? != 1 {
                return Ok(false);
            }
            let jitter = 3; // injected fixture draw
            let wake = now.checked_add(15 + jitter).ok_or("overflow")?;
            if wake >= deadline {
                return Ok(false);
            }
            t.insert("jitter", jitter)?;
            t.insert("wake", wake)?;
            t.insert("revision", 8)?;
        } else {
            if rev != 8 || now < read("wake")? {
                return Ok(false);
            }
            // Reserving intent only. No external call or dispatch charge.
            t.insert("owner", phase.parse::<u64>()?)?;
            t.insert("revision", 9)?;
        }
    }
    point(phase, "retry-before")?;
    tx.commit()?;
    point(phase, "retry-after")?;
    Ok(true)
}
fn inspect(dir: &Path, key: &str) -> Result<Option<u64>> {
    let db = Database::open(dir.join("retry"))?;
    let tx = db.begin_read()?;
    super::read(&tx, key)
}
pub(super) fn child(dir: &Path, phase: &str) -> Result<()> {
    if phase == "limit" {
        let mut handles = Vec::new();
        for _ in 0..=32 {
            match File::open("/dev/null") {
                Ok(f) => handles.push(f),
                Err(e) if e.raw_os_error() == Some(24) && !handles.is_empty() => {
                    handles.pop();
                    File::open("/dev/null")?;
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            }
        }
        return Err("descriptor limit ineffective".into());
    }
    if phase.starts_with("retry-") {
        update(dir, phase, Some(9), 20, true)?;
        return Err("missed kill".into());
    }
    println!("ready");
    io::stdout().flush()?;
    let mut byte = [0];
    io::stdin().read_exact(&mut byte)?;
    assert_eq!(byte, [1]);
    println!("{}", update(dir, phase, Some(9), 38, true)?);
    Ok(())
}
fn spawn(dir: &Path, phase: &str) -> Result<std::process::Child> {
    let mut p = Command::new(env::current_exe()?)
        .arg(dir)
        .arg(format!("coord-{phase}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let expected = if phase.starts_with("retry-") {
        phase
    } else {
        "ready"
    };
    let mut bytes = vec![0; expected.len() + 1];
    p.stdout.as_mut().unwrap().read_exact(&mut bytes)?;
    assert_eq!(bytes, format!("{expected}\n").as_bytes());
    Ok(p)
}
pub(super) fn run(root: &Path) -> Result<()> {
    for phase in ["retry-before", "retry-after"] {
        let dir = root.join(phase);
        fs::create_dir(&dir)?;
        File::create_new(dir.join("lock"))?;
        {
            let db = Database::create(dir.join("retry"))?;
            let mut tx = db.begin_write()?;
            tx.set_durability(Durability::Immediate)?;
            {
                let mut t = tx.open_table(TABLE)?;
                for (key, value) in [
                    ("revision", 7),
                    ("charged", 1),
                    ("cap", 2),
                    ("domain", 9),
                    ("origin", 20),
                    ("deadline", 60),
                    ("settled", 1),
                    ("effect_absent", 1),
                ] {
                    t.insert(key, value)?;
                }
            }
            tx.commit()?;
        }
        let mut p = spawn(&dir, phase)?;
        p.kill()?;
        assert!(!p.wait()?.success());
        let committed = phase == "retry-after";
        assert_eq!(
            inspect(&dir, "revision")?,
            Some(if committed { 8 } else { 7 })
        );
        assert_eq!(inspect(&dir, "wake")?, committed.then_some(38));
        assert_eq!(inspect(&dir, "jitter")?, committed.then_some(3));
        assert_eq!(
            update(&dir, "retry-recover", Some(9), 20, true)?,
            !committed
        );
        assert!(!update(&dir, "retry-recover", Some(9), 25, true)?);
        assert_eq!(inspect(&dir, "wake")?, Some(38));
        for (clock, now, live) in [
            (None, 38, true),
            (Some(8), 38, true),
            (Some(9), 37, true),
            (Some(9), 60, true),
            (Some(9), 38, false),
        ] {
            assert!(!update(&dir, "1", clock, now, live)?);
        }
        assert_eq!(inspect(&dir, "owner")?, None);
        let mut peers = [spawn(&dir, "1")?, spawn(&dir, "2")?];
        for p in &mut peers {
            p.stdin.take().unwrap().write_all(&[1])?;
        }
        let mut winners = vec![];
        for (i, p) in peers.into_iter().enumerate() {
            let out = p.wait_with_output()?;
            assert!(out.status.success());
            match out.stdout.as_slice() {
                b"true\n" => winners.push(i as u64 + 1),
                b"false\n" => (),
                _ => panic!("unexpected response"),
            }
        }
        assert_eq!(winners.len(), 1);
        assert!(!update(&dir, "3", Some(9), 39, true)?);
        assert_eq!(inspect(&dir, "owner")?, Some(winners[0]));
        assert_eq!(inspect(&dir, "revision")?, Some(9));
        assert_eq!(inspect(&dir, "charged")?, Some(1));
        println!("{phase} crash, retry recovery and exclusive process claim passed");
    }
    let status = Command::new("prlimit")
        .arg("--nofile=32:32")
        .arg("--")
        .arg(env::current_exe()?)
        .arg(root)
        .arg("coord-limit")
        .status()?;
    if !status.success() {
        return Err("native descriptor check failed".into());
    }
    println!("child descriptor exhaustion and reuse passed");
    Ok(())
}
