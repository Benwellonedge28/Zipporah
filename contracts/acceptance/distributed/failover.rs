//! Single authoritative Linux directory. Each request starts a new coordinator process.
//! Task, manifest, unexpired clock and trusted worker identities are fixed by this fixture.
#![forbid(unsafe_code)]
use std::{
    env,
    fs::{self, File},
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::Path,
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};

const OLD: &str = "epoch2 A held";
const FENCED: &str = "epoch3 unassigned held";
const NEW: &str = "epoch3 B held";
const DONE: &str = "epoch3 B held receipt17 publications1";

fn commit(root: &Path, row: &str) {
    let stage = root.join("stage");
    let mut file = File::create_new(&stage).unwrap();
    file.write_all(row.as_bytes()).unwrap();
    file.sync_all().unwrap();
    fs::rename(stage, root.join("row")).unwrap();
    File::open(root).unwrap().sync_all().unwrap();
}
fn read(root: &Path) -> String {
    fs::read_to_string(root.join("row")).unwrap()
}

#[test]
#[ignore = "invoked in a separate process by fenced_recovery"]
fn actor() {
    let root = Path::new(".");
    let lock = File::open("owner.lock").unwrap();
    lock.lock().unwrap();
    let row = read(root);
    let request = env::var("ZIP_FIXTURE_REQUEST").unwrap();
    match (row.as_str(), request.as_str()) {
        (OLD, "fence") => commit(root, FENCED),
        // Trusted proof of teardown and absence plus fresh dispatch authorization.
        (FENCED, "replace-proven") => commit(root, NEW),
        (NEW, "B3-17") => commit(root, DONE),
        (DONE, "B3-17") => process::exit(18), // stored receipt, no new publication
        (_, _) => process::exit(19), // unavailable owner, unknown cleanup, or stale/conflicting request
    }
    // Lose the reply after durable commit without running destructors.
    process::exit(20);
}

#[test]
fn fenced_recovery() {
    let root = env::temp_dir().join(format!(
        "zip-fence-{}-{}",
        process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    File::create_new(root.join("owner.lock")).unwrap();
    commit(&root, OLD);
    let spawn = |request: &str| {
        Command::new(env::current_exe().unwrap())
            .current_dir(&root)
            .args(["--ignored", "--exact", "actor"])
            .env("ZIP_FIXTURE_REQUEST", request)
            .stdout(process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let check = |request: &str, code: i32, expected: &str| {
        assert_eq!(
            spawn(request).wait().unwrap().code(),
            Some(code),
            "{request}"
        );
        assert_eq!(read(&root), expected);
    };
    check("owner-unavailable", 19, OLD);
    check("fence", 20, FENCED);
    check("fence", 19, FENCED);
    check("A2-17", 19, FENCED);
    check("replace-unknown", 19, FENCED);
    check("replace-proven", 20, NEW);
    check("A2-17", 19, NEW);
    check("A3-17", 19, NEW);
    let children = [spawn("B3-17"), spawn("B3-17")];
    let mut codes = children.map(|mut child| child.wait().unwrap().code().unwrap());
    codes.sort();
    assert_eq!(codes, [18, 20]);
    check("B3-17", 18, DONE);
    check("B3-18", 19, DONE);
    check("A2-17", 19, DONE);
    fs::remove_dir_all(root).unwrap();
}
