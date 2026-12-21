//! Local fixture roster for one service. Only public keys and references live here.
use std::fs::{self, File};
use std::io::Write;

fn current() -> Option<String> {
    fs::read_to_string("active").ok()
}

pub fn permits() -> bool {
    let Some(generation) = current() else {
        return false;
    };
    let reference = match generation.as_str() {
        "1" => "first.pub",
        "2" => "next.pub",
        _ => return false,
    };
    matches!((fs::read(reference),fs::read("A.pub")), (Ok(pin),Ok(peer)) if !pin.is_empty() && pin==peer)
}

// Caller owns the directory lock. Transitions are deliberately closed to rollback.
pub fn change() {
    let mut args = std::env::args().skip(2);
    let expected = args.next().unwrap();
    let next = args.next().unwrap();
    let interrupt = args.next().unwrap();
    if !matches!(
        (expected.as_str(), next.as_str()),
        ("1", "2") | ("1", "revoked") | ("2", "revoked")
    ) || current().as_ref() != Some(&expected)
    {
        println!("denied");
        return;
    }
    if next == "2" {
        let first = fs::read("first.pub").unwrap();
        let second = fs::read("next.pub").unwrap();
        if second.is_empty() || second == first {
            println!("denied");
            return;
        }
    }
    let mut f = File::create("activation.tmp").unwrap();
    f.write_all(next.as_bytes()).unwrap();
    f.sync_all().unwrap();
    if interrupt == "before" {
        std::process::exit(43)
    }
    fs::rename("activation.tmp", "active").unwrap();
    File::open(".").unwrap().sync_all().unwrap();
    if interrupt == "after" {
        std::process::exit(44)
    }
    println!("activated");
}
