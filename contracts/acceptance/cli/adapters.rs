//! In-process test port. No filesystem, supervisor, credential or network access.
use super::*;
use Failure::*;
struct Port<F> {
    connects: usize,
    calls: usize,
    down: bool,
    handle: F,
}
impl<F: FnMut(Request<'_>) -> Result<Receipt, Failure>> Gateway for Port<F> {
    fn connect(&mut self) -> Result<(), Failure> {
        self.connects += 1;
        if self.down {
            Err(Unavailable)
        } else {
            Ok(())
        }
    }
    fn submit(&mut self, r: Request<'_>) -> Result<Receipt, Failure> {
        self.calls += 1;
        (self.handle)(r)
    }
}
fn port<F: FnMut(Request<'_>) -> Result<Receipt, Failure>>(handle: F) -> Port<F> {
    Port {
        connects: 0,
        calls: 0,
        down: false,
        handle,
    }
}
fn run(g: &mut dyn Gateway, args: &[&str], id: u64, exit: u8) -> String {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut tokens = args.to_vec();
    tokens.push("--json");
    assert_eq!(
        invoke(
            &tokens,
            512,
            "local",
            NonZeroU64::new(id).unwrap(),
            g,
            Streams {
                out: &mut out,
                err: &mut err,
                scratch: &mut [0; 256]
            }
        ),
        exit
    );
    assert!(err.is_empty());
    let s = String::from_utf8(out).unwrap();
    if std::env::var_os("ZIP_FIXTURE_CAPTURE").is_some() {
        println!("ZIP_RECORD {exit} {}", s.trim_end());
    }
    assert!(s.ends_with("}\n") && s.lines().count() == 1 && !s.contains("PRIVATE"));
    assert!(s.contains(&format!("\"request_id\":\"{id}\"")));
    s
}
fn receipt(revision: u64, state: State) -> Result<Receipt, Failure> {
    Ok(Receipt {
        revision,
        state,
        effect: None,
    })
}
#[test]
fn arguments() {
    let mut g = port(|r| match r.mode {
        Mode::Change(n) => receipt(n, State::Committed),
        _ => panic!(),
    });
    for v in ["-1", "18446744073709551616", " 2", ""] {
        run(&mut g, &["server", "stop", "--expected-revision", v], 1, 2);
    }
    for args in [
        &["server", "stop", "--expected-revision"][..],
        &[
            "server",
            "stop",
            "--expected-revision",
            "1",
            "--expected-revision",
            "1",
        ],
        &["security", "audit", "--scope", "  "],
    ] {
        run(&mut g, args, 1, 2);
    }
    assert_eq!((g.connects, g.calls), (0, 0));
    for v in ["0", "18446744073709551615"] {
        assert!(
            run(&mut g, &["server", "stop", "--expected-revision", v], 1, 0)
                .contains(&format!("\"revision\":\"{v}\""))
        );
    }
}
#[test]
fn main() {
    let mut g = port(|_| receipt(7, State::Completed));
    for (verb, down, exit, counts, expected) in [
        (
            "bad",
            false,
            2,
            (0, 0),
            r#"{"code":"invalid_usage","request_id":"1","summary":"invalid_usage","retryable":false}"#,
        ),
        (
            "status",
            true,
            4,
            (1, 0),
            r#"{"code":"unavailable","request_id":"1","summary":"unavailable","retryable":false}"#,
        ),
        (
            "status",
            false,
            0,
            (2, 1),
            r#"{"result_type":"status","request_id":"1","state":"completed","revision":"7"}"#,
        ),
    ] {
        g.down = down;
        assert_eq!(run(&mut g, &[verb], 1, exit), format!("{expected}\n"));
        assert_eq!((g.connects, g.calls), counts);
    }
}
#[test]
fn output() {
    for (failure, exit) in [
        (Usage, 2),
        (Denied, 3),
        (Unavailable, 4),
        (Failed, 5),
        (Unknown, 5),
        (Conflict, 6),
        (Interrupted, 130),
    ] {
        let mut g = port(|r| {
            assert!(matches!(r.command, Command::Agent("PRIVATE")));
            Err(failure)
        });
        let record = run(&mut g, &["agent", "inspect", "PRIVATE"], 1, exit);
        assert!(record.contains(failure.code()));
    }
}
#[test]
fn agent() {
    let mut g = port(|r| match r.command {
        Command::Configure("A", "admin") => Err(Denied),
        Command::Configure("A", "allowed") if r.mode != Mode::Change(2) => Err(Conflict),
        _ => panic!(),
    });
    for (file, code) in [("admin", 3), ("allowed", 6)] {
        run(
            &mut g,
            &[
                "agent",
                "configure",
                "A",
                "--file",
                file,
                "--expected-revision",
                "1",
            ],
            1,
            code,
        );
    }
}
#[test]
fn assignment() {
    let mut accepted = None;
    let mut executions = 0;
    let mut g = port(|r| match r.command {
        Command::Assignment(Assignment::Run, "A") if r.mode == Mode::Change(1) => {
            if accepted.is_none() {
                executions += 1;
                accepted = Some(r.identity);
                return Err(Unknown);
            }
            assert_eq!(accepted, Some(r.identity));
            assert!(r.wait);
            Err(Interrupted)
        }
        Command::Assignment(Assignment::Status, "A") if accepted.is_some() => {
            receipt(2, State::Queued)
        }
        Command::Assignment(Assignment::Run, "A") => Err(Conflict),
        _ => panic!(),
    });
    let args = [
        "assignment",
        "run",
        "A",
        "--expected-revision",
        "1",
        "--wait",
    ];
    run(
        &mut g,
        &["assignment", "run", "A", "--expected-revision", "0"],
        4,
        6,
    );
    run(&mut g, &args, 5, 5);
    run(&mut g, &args, 5, 130);
    assert!(run(&mut g, &["assignment", "status", "A"], 6, 0).contains("queued"));
    assert_eq!(executions, 1);
}
#[test]
fn doctor() {
    let mut probes = [(true, false), (false, true)].into_iter();
    let mut g = port(|r| {
        assert!(matches!(r.command, Command::Doctor) && r.mode == Mode::Read);
        let (required, _optional) = probes.next().unwrap();
        if !required {
            return Err(Unavailable);
        }
        receipt(9, State::Completed)
    });
    assert!(run(&mut g, &["doctor"], 1, 0).contains("\"revision\":\"9\""));
    run(&mut g, &["doctor"], 2, 4);
}
#[test]
fn init() {
    let mut active: Option<(NonZeroU64, Option<String>, String)> = None;
    let mut attempts = 0;
    let mut default = "first";
    let mut g = port(|r| {
        if r.workspace != "local" {
            return Err(Denied);
        }
        let Command::Init(profile) = r.command else {
            panic!()
        };
        if let Some((id, explicit, _)) = &active {
            if *id != r.identity || profile != explicit.as_deref() {
                return Err(Conflict);
            }
            return receipt(1, State::Committed);
        }
        attempts += 1;
        if attempts == 1 {
            return Err(Interrupted);
        }
        active = Some((
            r.identity,
            profile.map(str::to_owned),
            profile.unwrap_or(default).to_owned(),
        ));
        default = "changed";
        Err(Unknown)
    });
    run(&mut g, &["init", "--workspace", "other"], 1, 3);
    for exit in [130, 5, 0] {
        run(&mut g, &["init"], 1, exit);
    }
    run(&mut g, &["init", "--profile", "changed"], 1, 6);
    assert_eq!(attempts, 2);
    assert_eq!(active.unwrap().2, "first");
    let mut g = port(|r| {
        assert!(matches!(r.command, Command::Init(Some("explicit"))));
        receipt(1, State::Committed)
    });
    run(&mut g, &["init", "--profile", "explicit"], 2, 0);
}
#[test]
fn memory() {
    let mut hits = [1, 0].into_iter();
    let mut published = 0;
    let mut g = port(|r| match r.command {
        Command::Search("PRIVATE", "other") => {
            let count = hits.next().unwrap();
            if r.workspace != "other" {
                return Err(Denied);
            }
            receipt(count, State::Completed)
        }
        Command::Export("local", "target") => {
            let captured_epoch = 3;
            let publish_epoch = 4;
            if captured_epoch != publish_epoch {
                return Err(Denied);
            }
            published += 1;
            receipt(1, State::Committed)
        }
        _ => panic!(),
    });
    let a = ["memory", "search", "PRIVATE", "--scope", "other"];
    assert_eq!(run(&mut g, &a, 1, 3), run(&mut g, &a, 1, 3));
    run(
        &mut g,
        &["memory", "export", "--scope", "local", "--output", "target"],
        2,
        3,
    );
    assert_eq!(published, 0)
}
#[test]
fn mesh() {
    let mut counts = (0, 0);
    let mut online = [false, true, true].into_iter();
    let mut g = port(|r| {
        let Command::Join(token) = r.command else {
            panic!()
        };
        if !online.next().unwrap() || token != "PRIVATE" {
            return Err(Denied);
        }
        counts.0 += 1;
        counts.1 += 1;
        receipt(1, State::Committed)
    });
    for (token, exit) in [("PRIVATE", 3), ("missing", 3), ("PRIVATE", 0)] {
        run(&mut g, &["mesh", "join", token], 1, exit);
    }
    assert_eq!(counts, (1, 1))
}
#[test]
fn model() {
    let mut registered = false;
    let mut calls = (0, 0);
    let mut g = port(|r| {
        let (online, lease) = (false, false);
        match r.command {
            Command::Model(Model::Import, "local") => registered = true,
            Command::Model(Model::Download, "remote") => {
                if !online {
                    return Err(Denied);
                }
                calls.0 += 1
            }
            Command::Model(Model::Load, "local") => {
                if !lease {
                    return Err(Denied);
                }
                calls.1 += 1
            }
            _ => panic!(),
        }
        receipt(1, State::Committed)
    });
    run(&mut g, &["model", "import", "local"], 1, 0);
    run(&mut g, &["model", "download", "remote"], 2, 3);
    run(
        &mut g,
        &["model", "load", "local", "--expected-revision", "1"],
        3,
        3,
    );
    assert!(registered);
    assert_eq!(calls, (0, 0))
}
#[test]
fn repository() {
    let mut head = 7;
    let mut g = port(|r| match r.command {
        Command::Instructions("R", "main", "a b") => {
            let pinned = head;
            head += 1;
            receipt(pinned, State::Completed)
        }
        Command::Clone("PRIVATE") => Err(Denied),
        _ => panic!(),
    });
    run(&mut g, &["repo", "inspect", "R"], 1, 2);
    assert_eq!(g.connects, 0);
    assert!(run(
        &mut g,
        &[
            "repo",
            "instructions",
            "R",
            "--path",
            "a b",
            "--revision",
            "main"
        ],
        2,
        0
    )
    .contains("\"revision\":\"7\""));
    run(&mut g, &["repo", "clone", "PRIVATE"], 3, 3);
    assert_eq!(head, 8)
}
#[test]
fn security() {
    let mut epoch = 1;
    let mut g = port(|r| {
        if epoch != 1 {
            return Err(Denied);
        }
        assert!(matches!(r.command, Command::Revoke("PRIVATE")) && r.mode == Mode::Change(epoch));
        epoch += 1;
        Ok(Receipt {
            revision: epoch,
            effect: Some(r.identity),
            state: State::Committed,
        })
    });
    let a = ["security", "revoke", "PRIVATE", "--expected-revision", "1"];
    assert!(run(&mut g, &a, 1, 0).contains("\"effect_receipt\":\"1\""));
    run(&mut g, &a, 1, 3);
    run(&mut g, &["security", "audit", "--scope", "PRIVATE"], 2, 3);
    assert_eq!(epoch, 2)
}
#[test]
fn server() {
    let mut running = None;
    let mut g = port(|r| match r.command {
        Command::Start => {
            let bound = std::net::Ipv4Addr::LOCALHOST;
            assert!(bound.is_loopback());
            running = Some((5, 1));
            receipt(1, State::Committed)
        }
        Command::Stop => {
            let (pid, generation) = running.unwrap();
            running = Some((pid, generation + 1));
            if running != Some((pid, generation)) || r.mode != Mode::Change(generation) {
                return Err(Conflict);
            }
            running = None;
            receipt(2, State::Committed)
        }
        _ => panic!(),
    });
    run(&mut g, &["server", "start"], 1, 0);
    run(
        &mut g,
        &["server", "stop", "--expected-revision", "1"],
        2,
        6,
    );
    assert_eq!(running, Some((5, 2)))
}
#[test]
fn workflow() {
    let mut scheduled = Vec::new();
    let mut source = [(0, 1)];
    let mut g = port(|r| {
        let edges = match r.command {
            Command::Workflow(Workflow::Validate, "cycle") => &[(0, 1), (1, 0)][..],
            Command::Workflow(Workflow::Validate, "missing") => &[(0, 2)][..],
            Command::Workflow(Workflow::Run, "ok") => &source[..],
            _ => panic!(),
        };
        if edges
            .iter()
            .any(|&(a, b)| a >= 2 || b >= 2 || a == b || edges.contains(&(b, a)))
        {
            return Err(Failed);
        }
        let pinned = edges.to_vec();
        source[0] = (1, 0);
        if r.mode == Mode::Create {
            scheduled.extend(pinned)
        }
        receipt(1, State::Queued)
    });
    for name in ["cycle", "missing"] {
        run(&mut g, &["workflow", "validate", name], 1, 5);
    }
    run(&mut g, &["workflow", "run", "ok"], 2, 0);
    assert_eq!(scheduled, [(0, 1)]);
    assert_eq!(source, [(1, 0)])
}
