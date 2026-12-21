//! Local fixture roster for one service. Only public keys and references live here.
use std::fs::{self, File};
use std::io::Write;

fn current() -> Option<String> {
    fs::read_to_string("active").ok()
}

fn pending() -> bool {
    std::path::Path::new("intent").try_exists().unwrap_or(true)
}

pub fn permits() -> bool {
    if pending() {
        return false;
    }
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
    if next == "2" && pending() {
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
    publish(&next, &interrupt);
}
fn publish(next: &str, interrupt: &str) {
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

// One stable service with a single authorized generation change.
fn intent() -> Option<String> {
    let first = fs::read("first.pub").ok()?;
    let next = fs::read("next.pub").ok()?;
    if first.is_empty() || next.is_empty() || first == next {
        return None;
    }
    Some(format!(
        "provider-1/service-A/1/2/{}/{}",
        super::hash(&first),
        super::hash(&next)
    ))
}

fn record(path: &str, bytes: &[u8]) {
    let mut f = File::create_new(path).unwrap();
    f.write_all(bytes).unwrap();
    f.sync_all().unwrap();
    File::open(".").unwrap().sync_all().unwrap();
}

pub fn prepare() {
    if pending() || current().as_deref() != Some("1") {
        println!("blocked");
        return;
    }
    let Some(id) = intent() else {
        println!("blocked");
        return;
    };
    record("intent", id.as_bytes());
    println!("prepared");
}

// Synthetic provider uses a separate directory and exits without a response.
pub fn provider() {
    let id = std::env::args().nth(2).unwrap();
    record("mutation", id.as_bytes());
    std::process::exit(45)
}

pub fn reconcile() {
    let Some(id) = intent() else {
        println!("blocked");
        return;
    };
    let proven = fs::read_to_string("../provider/mutation").ok().as_ref() == Some(&id);
    if !proven || fs::read_to_string("intent").ok().as_ref() != Some(&id) {
        println!("blocked");
        return;
    }
    match current().as_deref() {
        Some("1") => publish("2", &std::env::args().nth(2).unwrap()),
        Some("2") => println!("confirmed"),
        Some("revoked") => println!("revoked"),
        _ => {
            println!("blocked");
            return;
        }
    }
    fs::remove_file("intent").unwrap();
    File::open(".").unwrap().sync_all().unwrap();
}

// This command revokes the entire fixture service, including any replacement.
pub fn revoke_service() {
    match current().as_deref() {
        Some("1" | "2") => publish("revoked", "none"),
        Some("revoked") => println!("revoked"),
        _ => println!("blocked"),
    }
}
