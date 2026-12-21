#![forbid(unsafe_code)]
mod generation;
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::Path,
    process::{Command, Stdio},
};
const DATA: &[u8] = b"abcdefgh";
fn hash(input: &[u8]) -> String {
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()[..64].to_owned()
}
#[derive(Clone, Copy)]
struct Request {
    node: char,
    channel: u8,
    task: u8,
    nonce: u64,
    offset: usize,
    class: u8,
    dest: u8,
    tenant: u8,
    locality: u8,
    admitted: usize,
    grant: u64,
}
const FIRST: Request = Request {
    node: 'A',
    channel: 1,
    task: 7,
    nonce: 1,
    offset: 0,
    class: 1,
    dest: 1,
    tenant: 1,
    locality: 1,
    admitted: 8,
    grant: 7,
};
fn proof(r: Request) {
    fs::write(
        "proof",
        format!(
            "fixture-v2|{}|{}|{}|{}|50|{}|{}|{}|{}|{}|{}|{}|8|{}",
            r.node,
            r.channel,
            r.task,
            r.nonce,
            r.offset,
            r.class,
            r.dest,
            r.tenant,
            r.locality,
            r.admitted,
            r.grant,
            hash(DATA)
        ),
    )
    .unwrap()
}
fn sign(r: Request, key: char) {
    proof(r);
    assert!(Command::new("openssl")
        .args([
            "pkeyutl",
            "-sign",
            "-rawin",
            "-inkey",
            &format!("{key}.key"),
            "-in",
            "proof",
            "-out",
            "sig"
        ])
        .status()
        .unwrap()
        .success())
}
fn authenticate(r: Request, channel: u8, task: u8, now: u64) -> bool {
    if r.channel != channel || r.task != task || now >= 50 || !matches!(r.node, 'A' | 'B') {
        return false;
    }
    proof(r);
    if !Command::new("openssl")
        .args([
            "pkeyutl",
            "-verify",
            "-rawin",
            "-pubin",
            "-inkey",
            &format!("{}.pub", r.node),
            "-in",
            "proof",
            "-sigfile",
            "sig",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
    {
        return false;
    }
    match File::create_new(format!("nonce-{}-{}", r.node, r.nonce)) {
        Ok(f) => {
            f.sync_all().unwrap();
            true
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => false,
        Err(e) => panic!("{e}"),
    }
}
#[derive(Debug, PartialEq)]
enum Outcome {
    Denied,
    MembershipDenied,
    Invalid,
    RemoteResultInvalid,
    Prefix,
    Visible,
}
use Outcome::*;
fn allowed(r: Request, current_grant: u64) -> bool {
    r.node == 'A'
        && r.class == 1
        && r.dest == 1
        && r.tenant == 1
        && r.locality == 1
        && r.grant == current_grant
        && r.admitted >= DATA.len()
}
fn transfer(r: Request, bytes: &[u8], live: bool, sent: &mut usize) -> Outcome {
    if !authenticate(r, 1, 7, 49) {
        return MembershipDenied;
    }
    if !allowed(r, 7) {
        return Denied;
    }
    if !matches!(r.offset, 0 | 4) || bytes.len() != 4 || Path::new("visible").exists() {
        return Invalid;
    }
    let mut staged = match bounded("prefix") {
        Ok(v) => v,
        Err(e) if e.kind() == ErrorKind::NotFound => vec![],
        Err(e) => panic!("{e}"),
    };
    if staged.len() != r.offset || hash(&staged) != hash(&DATA[..r.offset]) {
        return Invalid;
    }
    // Inject a grant revision change immediately before handoff.
    if !allowed(r, if live { 7 } else { 8 }) {
        return Denied;
    }
    *sent += bytes.len();
    if hash(bytes) != hash(&DATA[r.offset..r.offset + 4]) {
        return RemoteResultInvalid;
    }
    staged.extend_from_slice(bytes);
    let mut file = File::create_new("pending").unwrap();
    file.write_all(&staged).unwrap();
    file.sync_all().unwrap();
    if staged.len() == 8 && std::env::args().nth(1).as_deref() == Some("resume") {
        std::process::exit(42);
    }
    finish(staged.len())
}
fn bounded(path: &str) -> std::io::Result<Vec<u8>> {
    let mut data = vec![];
    File::open(path)?.take(9).read_to_end(&mut data)?;
    Ok(data)
}
fn finish(length: usize) -> Outcome {
    let stored = bounded("pending").unwrap();
    if stored.len() != length || !matches!(length, 4 | 8) || hash(&stored) != hash(&DATA[..length])
    {
        fs::remove_file("pending").unwrap();
        return Invalid;
    }
    let result = if length == 8 {
        fs::rename("pending", "visible").unwrap();
        fs::remove_file("prefix").unwrap();
        Visible
    } else {
        fs::rename("pending", "prefix").unwrap();
        Prefix
    };
    File::open(".").unwrap().sync_all().unwrap();
    result
}
fn start() {
    let mut sent = 0;
    sign(FIRST, 'A');
    assert!(!authenticate(FIRST, 2, 7, 49));
    assert!(!authenticate(FIRST, 1, 8, 49));
    assert!(!authenticate(FIRST, 1, 7, 50));
    assert!(!authenticate(Request { offset: 4, ..FIRST }, 1, 7, 49));
    for altered in [
        Request { tenant: 2, ..FIRST },
        Request {
            locality: 2,
            ..FIRST
        },
        Request {
            admitted: 9,
            ..FIRST
        },
        Request { grant: 8, ..FIRST },
    ] {
        assert!(!authenticate(altered, 1, 7, 49));
    }
    sign(FIRST, 'B');
    assert_eq!(transfer(FIRST, b"abcd", true, &mut sent), MembershipDenied);
    for (request, live) in [
        (
            Request {
                node: 'B',
                nonce: 2,
                ..FIRST
            },
            true,
        ),
        (
            Request {
                class: 2,
                nonce: 3,
                ..FIRST
            },
            true,
        ),
        (
            Request {
                dest: 2,
                nonce: 4,
                ..FIRST
            },
            true,
        ),
        (Request { nonce: 5, ..FIRST }, false),
        (
            Request {
                tenant: 2,
                nonce: 20,
                ..FIRST
            },
            true,
        ),
        (
            Request {
                locality: 2,
                nonce: 21,
                ..FIRST
            },
            true,
        ),
        (
            Request {
                admitted: 7,
                nonce: 22,
                ..FIRST
            },
            true,
        ),
        (
            Request {
                grant: 6,
                nonce: 23,
                ..FIRST
            },
            true,
        ),
    ] {
        sign(request, request.node);
        assert_eq!(transfer(request, b"abcd", live, &mut sent), Denied);
    }
    assert_eq!(sent, 0);
    assert!(!Path::new("prefix").exists());
    println!("identity binding, signature, expiry and zero-byte policy denials passed");
    sign(FIRST, 'A');
    assert_eq!(transfer(FIRST, b"abcd", true, &mut sent), Prefix);
    assert_eq!(sent, 4);
    assert!(!Path::new("visible").exists());
}
fn resume() {
    let mut sent = 0;
    assert_eq!(transfer(FIRST, b"abcd", true, &mut sent), MembershipDenied);
    assert_eq!(fs::read("prefix").unwrap(), b"abcd");
    let tail = Request {
        offset: 4,
        nonce: 6,
        ..FIRST
    };
    for (nonce, offset, bytes, expected) in [
        (6, 0, &b"abcd"[..], Invalid),
        (7, 4, b"efghi", Invalid),
        (8, 4, b"efg", Invalid),
        (9, 4, b"efgx", RemoteResultInvalid),
    ] {
        let r = Request {
            nonce,
            offset,
            ..FIRST
        };
        sign(r, 'A');
        assert_eq!(transfer(r, bytes, true, &mut sent), expected);
        assert!(!Path::new("visible").exists());
        assert_eq!(fs::read("prefix").unwrap(), b"abcd");
    }
    assert_eq!(sent, 4);
    fs::write("prefix", b"abcz").unwrap();
    let r = Request { nonce: 10, ..tail };
    sign(r, 'A');
    assert_eq!(transfer(r, b"efgh", true, &mut sent), Invalid);
    assert_eq!(sent, 4);
    assert!(!Path::new("visible").exists());
    fs::write("prefix", b"abcd").unwrap();
    // Inject storage damage after both chunk checks, before final publication.
    fs::write("pending", b"abcdefgz").unwrap();
    assert_eq!(finish(8), Invalid);
    assert!(!Path::new("visible").exists());
    assert_eq!(fs::read("prefix").unwrap(), b"abcd");
    println!("full artifact digest mismatch blocked publication");
    let r = Request { nonce: 11, ..tail };
    sign(r, 'A');
    transfer(r, b"efgh", true, &mut sent);
    panic!("missed interruption");
}
fn recover() {
    assert!(!Path::new("pending").exists());
    assert_eq!(bounded("prefix").unwrap(), b"abcd");
    assert!(!Path::new("visible").exists());
    let mut sent = 0;
    let r = Request {
        offset: 4,
        nonce: 11,
        ..FIRST
    };
    assert_eq!(transfer(r, b"efgh", true, &mut sent), MembershipDenied);
    assert_eq!(sent, 0);
    assert!(!Path::new("visible").exists());
    let fresh = Request { nonce: 12, ..r };
    sign(fresh, 'A');
    assert_eq!(transfer(fresh, b"efgh", true, &mut sent), Visible);
    println!("interruption after sync, pending discard and fresh nonce recovery passed");
    assert_eq!(fs::read("visible").unwrap(), DATA);
    assert_eq!(sent, 4);
    assert!(!Path::new("prefix").exists());
    println!("process restart, nonce replay, offset, length, corrupt prefix and tail, verified promotion passed");
}
// Fixed task and worker. The TLS harness supplies the verified peer key and
// a fresh owner challenge. The wire reply carries offset and signature.
fn bridge(mode: &str) {
    let mut args = std::env::args().skip(2);
    let nonce = args.next().unwrap().parse().unwrap();
    let offset = args.next().unwrap().parse().unwrap();
    let r = Request {
        nonce,
        offset,
        ..FIRST
    };
    assert!(matches!(offset, 0 | 4));
    match mode {
        "request" => {
            sign(r, 'A');
        }
        "authorize" => {
            if generation::permits() && authenticate(r, 1, 7, 49) && allowed(r, 7) {
                std::io::stdout()
                    .write_all(&DATA[offset..offset + 4])
                    .unwrap();
            }
        }
        "receive" => {
            let mut sent = 0;
            let bytes = bounded("chunk").unwrap();
            println!("{:?}", transfer(r, &bytes, true, &mut sent));
        }
        _ => unreachable!(),
    }
}
fn main() {
    let lock = File::open(".").unwrap();
    lock.lock().unwrap();
    let phase = std::env::args().nth(1);
    if phase.as_deref() == Some("recover") {
        assert_eq!(bounded("pending").unwrap(), DATA);
    }
    // Only the lock holder can discard uncommitted staging bytes.
    match fs::remove_file("pending") {
        Ok(()) => File::open(".").unwrap().sync_all().unwrap(),
        Err(e) if e.kind() == ErrorKind::NotFound => (),
        Err(e) => panic!("{e}"),
    }
    match phase.as_deref() {
        Some(mode @ ("request" | "authorize" | "receive")) => bridge(mode),
        Some("prepare") => generation::prepare(),
        Some("provider") => generation::provider(),
        Some("reconcile") => generation::reconcile(),
        Some("revoke-service") => generation::revoke_service(),
        Some("permitted") => println!("{}", generation::permits()),
        Some("activate") => generation::change(),
        Some("recover") => recover(),
        Some("start") => start(),
        Some("resume") => resume(),
        _ => panic!("phase"),
    }
}
