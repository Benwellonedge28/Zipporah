//! Closed-world Linux qualification fixture. All paths are under a new private test directory.
#![forbid(unsafe_code)]
mod distributed;
mod recovery;
mod retry;
use redb::{
    Database, Durability, ReadOnlyDatabase, ReadTransaction, ReadableDatabase, ReadableTable,
    TableDefinition,
};
use std::{
    env,
    fs::{self, File},
    io::{self, BufRead, Write},
    path::Path,
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TABLE: TableDefinition<&str, u64> = TableDefinition::new("fixture_v1");
const KEYS: [&str; 6] = [
    "generation",
    "record",
    "links",
    "stream",
    "outbox",
    "receipt",
];
const OBJ: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const PAYLOAD: &[u8] = b"abc";
fn sync(dir: &Path) -> Result<()> {
    File::open(dir)?.sync_all()?;
    Ok(())
}
fn read(tx: &ReadTransaction, key: &str) -> Result<Option<u64>> {
    let t = tx.open_table(TABLE)?;
    let value = t.get(key)?.map(|v| v.value());
    Ok(value)
}
fn schema(db: &impl ReadableDatabase) -> Result<()> {
    if read(&db.begin_read()?, "schema")? != Some(1) {
        return Err("unsupported format".into());
    }
    Ok(())
}
fn init(dir: &Path, edition: u64) -> Result<()> {
    fs::create_dir(dir)?;
    let db = Database::create(dir.join("db"))?;
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    tx.open_table(TABLE)?.insert("schema", edition)?;
    tx.commit()?;
    drop(db);
    sync(dir)
}
fn open(dir: &Path) -> Result<Database> {
    let file = dir.join("db");
    schema(&ReadOnlyDatabase::open(&file)?)?;
    let db = Database::open(file)?;
    schema(&db)?;
    Ok(db)
}
fn verify(dir: &Path) -> Result<()> {
    let p = dir.join(OBJ);
    if !p.symlink_metadata()?.is_file() || fs::read(p)? != PAYLOAD {
        return Err("corrupt object".into());
    }
    Ok(())
}
fn promote(dir: &Path) -> Result<()> {
    stage_and_link(dir, "staging", "", None)
}
fn stage_and_link(
    dir: &Path,
    name: &str,
    at: &str,
    barrier: Option<&std::sync::Barrier>,
) -> Result<()> {
    let stage = dir.join(name);
    let mut f = File::create_new(&stage)?;
    f.write_all(PAYLOAD)?;
    f.sync_all()?;
    drop(f);
    point(at, "before_promote")?;
    if let Some(b) = barrier {
        b.wait();
    }
    match fs::hard_link(&stage, dir.join(OBJ)) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    fs::remove_file(stage)?;
    sync(dir)?;
    verify(dir)
}
fn point(requested: &str, actual: &str) -> Result<()> {
    if actual == requested {
        println!("{actual}");
        io::stdout().flush()?;
        // Parent terminates us without running transaction or database destructors.
        std::thread::sleep(std::time::Duration::from_secs(20));
        return Err("parent did not terminate child".into());
    }
    Ok(())
}
fn put(db: &Database, dir: &Path, intent: u64, at: &str) -> Result<bool> {
    verify(dir)?;
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    {
        let mut table = tx.open_table(TABLE)?;
        let prior = table.get("receipt")?.map(|v| v.value());
        // This single-operation fixture permits only empty or complete state.
        for key in KEYS.into_iter().filter(|k| *k != "receipt") {
            if table.get(key)?.map(|v| v.value()) != prior.map(|_| 1) {
                return Err("inconsistent transaction".into());
            }
        }
        if let Some(d) = prior {
            if d != intent {
                return Err("conflicting replay".into());
            }
            return Ok(false);
        }
        for key in KEYS {
            table.insert(key, if key == "receipt" { intent } else { 1 })?;
        }
    }
    point(at, "before_commit")?;
    tx.commit()?;
    point(at, "after_commit")?;
    Ok(true)
}
fn check(db: &impl ReadableDatabase, dir: &Path, full: bool) -> Result<()> {
    let t = db.begin_read()?;
    for k in KEYS {
        let expected = if full {
            Some(if k == "receipt" { 42 } else { 1 })
        } else {
            None
        };
        if read(&t, k)? != expected {
            return Err(format!("wrong or partial state at {k}").into());
        }
    }
    if full {
        verify(dir)?
    }
    Ok(())
}
fn crash(dir: &Path, at: &str) -> Result<()> {
    init(dir, 1)?;
    let mut child = Command::new(env::current_exe()?)
        .arg(dir)
        .arg(at)
        .stdout(Stdio::piped())
        .spawn()?;
    let mut line = String::new();
    io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut line)?;
    if line.trim() != at {
        let _ = child.kill();
        let status = child.wait()?;
        return Err(format!("writer failed before {at}: {status}").into());
    }
    child.kill()?;
    assert!(!child.wait()?.success());
    // A dirty store can require redb repair. Only these known synthetic roots may take this path.
    let db = Database::open(dir.join("db"))?;
    schema(&db)?;
    let committed = at == "after_commit";
    check(&db, dir, committed)?;
    if at == "before_promote" {
        assert!(!dir.join(OBJ).exists());
        assert_eq!(fs::read(dir.join("staging"))?, PAYLOAD);
        fs::remove_file(dir.join("staging"))?;
        promote(dir)?;
    } else {
        verify(dir)?;
    }
    assert_eq!(put(&db, dir, 42, "")?, !committed);
    assert!(!put(&db, dir, 42, "")?);
    assert!(put(&db, dir, 43, "").is_err());
    check(&db, dir, true)?;
    drop(db);
    check(&open(dir)?, dir, true)?;
    println!("{at} kill, recovery and replay passed");
    Ok(())
}
fn copy_root(src: &Path, dst: &Path) -> Result<()> {
    let mut names = fs::read_dir(src)?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<io::Result<Vec<_>>>()?;
    names.sort();
    if names != [OBJ, "db"] {
        return Err("unexpected archive entries".into());
    }
    for n in &names {
        if !src.join(n).symlink_metadata()?.is_file() {
            return Err("invalid entry".into());
        }
    }
    let ro = ReadOnlyDatabase::open(src.join("db"))?;
    schema(&ro)?;
    check(&ro, src, true)?;
    drop(ro);
    fs::create_dir(dst)?;
    for n in names {
        let mut out = File::create_new(dst.join(&n))?;
        io::copy(&mut File::open(src.join(n))?, &mut out)?;
        out.sync_all()?;
    }
    sync(dst)?;
    sync(dst.parent().unwrap())?;
    let ro = ReadOnlyDatabase::open(dst.join("db"))?;
    schema(&ro)?;
    check(&ro, dst, true)
}
fn partial_states(dir: &Path) -> Result<()> {
    init(dir, 1)?;
    promote(dir)?;
    let db = open(dir)?;
    let full = (1usize << KEYS.len()) - 1;
    let mut failures = Vec::new();
    for mask in 1..full {
        let tx = db.begin_write()?;
        let mut expected = Vec::new();
        {
            let mut table = tx.open_table(TABLE)?;
            for (i, key) in KEYS.into_iter().enumerate() {
                let value = if key == "receipt" { 42 } else { 1 };
                if mask & (1 << i) != 0 {
                    table.insert(key, value)?;
                    expected.push(Some(value));
                } else {
                    table.remove(key)?;
                    expected.push(None);
                }
            }
        }
        tx.commit()?;
        let result = put(&db, dir, 42, "");
        let snapshot = db.begin_read()?;
        let observed = KEYS
            .map(|key| read(&snapshot, key))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        if !matches!(result,Err(ref e) if e.to_string()=="inconsistent transaction")
            || observed != expected
        {
            failures.push(mask);
        }
    }
    assert!(failures.is_empty(), "failed masks: {failures:?}");
    println!(
        "{} partial transaction states rejected without metadata changes",
        full - 1
    );
    Ok(())
}
fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let root = args.next().ok_or("missing root")?;
    let root = Path::new(&root);
    if let Some(at) = args.next() {
        let phase = at.to_str().ok_or("phase")?;
        if let Some(stop) = phase.strip_prefix("coord-") {
            return retry::child(root, stop);
        }
        if let Some(stop) = phase.strip_prefix("journal-") {
            return recovery::child(root, stop);
        }
        stage_and_link(root, "staging", phase, None)?;
        point(phase, "after_promote")?;
        let db = open(root)?;
        put(&db, root, 42, at.to_str().ok_or("phase")?)?;
        return Err("missed stop point".into());
    }
    fs::create_dir(root)?;
    recovery::run(root)?;
    distributed::run(root)?;
    retry::run(root)?;
    for at in [
        "before_promote",
        "after_promote",
        "before_commit",
        "after_commit",
    ] {
        crash(&root.join(at), at)?
    }
    partial_states(&root.join("partial"))?;
    let dir = root.join("original");
    init(&dir, 1)?;
    let db = open(&dir)?;
    assert!(Database::open(dir.join("db")).is_err());
    let old = db.begin_read()?;
    assert!(put(&db, &dir, 42, "").is_err());
    check(&db, &dir, false)?;
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| stage_and_link(&dir, "left", "", Some(&barrier)).unwrap());
        stage_and_link(&dir, "right", "", Some(&barrier)).unwrap();
        a.join().unwrap();
    });
    promote(&dir)?;
    assert_eq!(fs::read_dir(&dir)?.count(), 2);
    assert!(put(&db, &dir, 42, "")?);
    for k in KEYS {
        assert!(read(&old, k)?.is_none())
    }
    drop(old);
    check(&db, &dir, true)?;
    drop(db);
    println!("writer exclusion, snapshot isolation, missing object and duplicate promotion passed");
    let backup = root.join("backup");
    let restored = root.join("restored");
    copy_root(&dir, &backup)?;
    copy_root(&backup, &restored)?;
    let restored_db = open(&restored)?;
    check(&restored_db, &restored, true)?;
    assert!(!put(&restored_db, &restored, 42, "")?);
    let rejected = root.join("rejected");
    fs::write(backup.join("extra"), b"x")?;
    assert!(copy_root(&backup, &rejected).is_err());
    fs::remove_file(backup.join("extra"))?;
    fs::write(backup.join(OBJ), b"bad")?;
    assert!(copy_root(&backup, &rejected).is_err());
    assert!(promote(&backup).is_err());
    assert_eq!(fs::read(backup.join(OBJ))?, b"bad");
    fs::remove_file(backup.join(OBJ))?;
    assert!(copy_root(&backup, &rejected).is_err());
    assert!(!rejected.exists());
    println!("cold backup, restore, replay, extra, corrupt and missing object cases passed");
    let wrong = root.join("wrong");
    init(&wrong, 2)?;
    let prior = fs::read(wrong.join("db"))?;
    assert!(open(&wrong).is_err());
    assert_eq!(prior, fs::read(wrong.join("db"))?);
    println!("unsupported schema preserved byte for byte");
    Ok(())
}
