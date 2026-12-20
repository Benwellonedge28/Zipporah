//! Synthetic, single-workspace gateway and command routing examples.
//! No file, IPC, credential, provider or daemon access.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Command {
    Init(u8),
    Doctor,
    Configure { elevate: bool },
    Run,
    Search(u8),
    Join { invited: bool },
    Import,
    Download,
    Inspect(Option<u64>),
    Revoke,
    Stop(u64),
    Workflow { cycle: bool },
}
#[derive(Debug, PartialEq, Clone, Copy)]
#[repr(u8)]
enum Outcome {
    Ok = 0,
    Usage = 2,
    Denied = 3,
    Unavailable = 4,
    Unknown = 5,
    Conflict = 6,
    Interrupted = 130,
}
#[derive(Default)]
struct Gateway {
    offline: bool,
    down: bool,
    revoked: bool,
    missing_isolation: bool,
    profile: Option<u8>,
    running: bool,
    service: Option<u64>,
    connections: usize,
    dispatches: usize,
    network: usize,
    receipts: BTreeMap<u64, (Command, u64)>,
    revision: u64,
}
impl Gateway {
    fn send(&mut self, c: Command, id: u64, expected: u64, lose_reply: bool) -> Outcome {
        use Command::*;
        use Outcome::*;
        if matches!(c, Inspect(None) | Workflow { cycle: true }) {
            return Usage;
        }
        self.connections += 1;
        if self.down {
            return Unavailable;
        }
        self.dispatches += 1;
        if self.revoked
            || matches!(c, Configure { elevate: true } | Join { invited: false })
            || matches!(c,Search(scope) if scope!=1)
            || self.offline && matches!(c, Join { .. } | Download)
        {
            return Denied;
        }
        if let Some(prior) = self.receipts.get(&id) {
            return if *prior == (c, expected) {
                Ok
            } else {
                Conflict
            };
        }
        if matches!(c, Doctor | Search(_) | Inspect(_)) {
            return if c == Doctor && self.missing_isolation {
                Unavailable
            } else {
                Ok
            };
        }
        if expected != self.revision {
            return Conflict;
        }
        match c {
            Init(profile) => match self.profile {
                Some(p) if p != profile => return Conflict,
                Some(_) => return Ok,
                None => self.profile = Some(profile),
            },
            Run => self.running = true,
            Revoke => self.revoked = true,
            Stop(service) if self.service != Some(service) => return Conflict,
            Stop(_) => self.service = None,
            Join { .. } | Download => self.network += 1,
            _ => (),
        }
        self.receipts.insert(id, (c, expected));
        self.revision += 1;
        if lose_reply {
            Unknown
        } else {
            Ok
        }
    }
}
use Command::*;
use Outcome::*;
fn revision(args: &[&str]) -> Option<u64> {
    match args {
        ["--expected-revision", s] if s.bytes().all(|c| c.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    }
}
#[test]
fn arguments() {
    assert_eq!(revision(&["--expected-revision", "7"]), Some(7));
    for s in ["-1", "+1", "18446744073709551616", ""] {
        assert_eq!(revision(&["--expected-revision", s]), None)
    }
    assert_eq!(
        revision(&["--expected-revision", "7", "--expected-revision", "8"]),
        None
    );
}
#[test]
fn main_routing() {
    let mut g = Gateway {
        down: true,
        ..Default::default()
    };
    assert_eq!(g.send(Inspect(None), 1, 0, false), Usage);
    assert_eq!(g.connections, 0);
    assert_eq!(g.send(Doctor, 1, 0, false), Unavailable);
    assert_eq!((g.connections, g.dispatches), (1, 0));
    g.down = false;
    assert_eq!(g.send(Doctor, 1, 0, false), Ok);
    assert_eq!(g.dispatches, 1);
}
#[test]
fn init() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Init(1), 1, 0, true), Unknown);
    assert_eq!(g.send(Init(1), 1, 0, false), Ok);
    assert_eq!(g.send(Init(2), 2, 1, false), Conflict);
    assert_eq!((g.profile, g.revision, g.network), (Some(1), 1, 0));
}
#[test]
fn doctor() {
    let mut g = Gateway {
        missing_isolation: true,
        ..Default::default()
    };
    assert_eq!(g.send(Doctor, 1, 0, false), Unavailable);
    assert!(g.receipts.is_empty())
}
#[test]
fn agent() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Configure { elevate: true }, 1, 0, false), Denied);
    assert_eq!(g.revision, 0)
}
#[test]
fn assignment() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Run, 1, 7, false), Conflict);
    assert!(!g.running);
    assert_eq!(g.send(Run, 2, 0, true), Unknown);
    assert_eq!(g.send(Run, 2, 0, false), Ok);
    assert_eq!(g.revision, 1);
    assert_eq!(g.send(Init(1), 2, 0, false), Conflict);
    assert_eq!(observe(&g, true, 1), Wait::Finished(Interrupted));
    assert_eq!(observe(&g, false, 0), Wait::Expired);
    assert_eq!(g.receipts.len(), 1);
    assert!(g.running);
}
#[derive(Debug, PartialEq)]
enum Wait {
    Pending,
    Expired,
    Finished(Outcome),
}
fn observe(g: &Gateway, interrupted: bool, remaining_ms: u64) -> Wait {
    if !g.running {
        return Wait::Finished(Ok);
    }
    if interrupted {
        return Wait::Finished(Interrupted);
    }
    if remaining_ms == 0 {
        Wait::Expired
    } else {
        Wait::Pending
    }
}
#[test]
fn memory() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Search(2), 1, 0, false), Denied);
    assert_eq!(g.send(Search(1), 2, 0, false), Ok)
}
#[test]
fn mesh() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Join { invited: false }, 1, 0, false), Denied);
    g.offline = true;
    assert_eq!(g.send(Join { invited: true }, 2, 0, false), Denied);
    assert_eq!(g.network, 0);
}
#[test]
fn model() {
    let mut g = Gateway {
        offline: true,
        ..Default::default()
    };
    assert_eq!(g.send(Import, 1, 0, false), Ok);
    assert_eq!(g.send(Download, 2, 1, false), Denied);
    assert_eq!(g.network, 0)
}
#[test]
fn repository() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Inspect(None), 1, 0, false), Usage);
    assert_eq!(g.send(Inspect(Some(3)), 2, 0, false), Ok);
    assert_eq!(g.dispatches, 1)
}
#[test]
fn security() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Run, 1, 0, false), Ok);
    assert_eq!(g.send(Revoke, 2, 1, false), Ok);
    assert_eq!(g.send(Run, 1, 0, false), Denied);
    assert_eq!(g.send(Run, 3, 2, false), Denied)
}
#[test]
fn server() {
    let mut g = Gateway {
        service: Some(9),
        ..Default::default()
    };
    assert_eq!(g.send(Stop(8), 1, 0, false), Conflict);
    assert_eq!(g.service, Some(9));
    assert_eq!(g.send(Stop(9), 2, 0, false), Ok);
    assert_eq!(g.service, None)
}
#[test]
fn workflow() {
    let mut g = Gateway::default();
    assert_eq!(g.send(Workflow { cycle: true }, 1, 0, false), Usage);
    assert_eq!(g.dispatches, 0)
}
fn render(outcome: Outcome, _private_diagnostic: &str) -> (u8, String, String) {
    let code = outcome as u8;
    (code,format!("{{\"code\":{code},\"request_id\":\"fixture\",\"summary\":\"check status\",\"retryable\":false}}\n"),String::new())
}
#[test]
fn output() {
    for (state, exit) in [
        (Usage, 2),
        (Denied, 3),
        (Unavailable, 4),
        (Unknown, 5),
        (Conflict, 6),
        (Interrupted, 130),
    ] {
        let (code, out, err) = render(state, "SYNTHETIC_PRIVATE");
        assert_eq!(code, exit);
        assert_eq!(out.lines().count(), 1);
        assert!(err.is_empty());
        assert!(!out.contains("PRIVATE"));
        assert!(out.contains("\"retryable\":false"));
    }
}
