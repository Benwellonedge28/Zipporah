//! CLI translation and output contract. The only gateway in this harness is synthetic.
#![forbid(unsafe_code)]
pub mod arguments;
use arguments::{Assignment, Command, Model, Workflow};
use std::{
    io::{self, Write},
    num::NonZeroU64,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Read,
    Create,
    Change(u64),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure {
    Usage,
    Denied,
    Unavailable,
    Failed,
    Conflict,
    Interrupted,
    Unknown,
}
impl Failure {
    pub fn exit(self) -> u8 {
        match self {
            Self::Usage => 2,
            Self::Denied => 3,
            Self::Unavailable => 4,
            Self::Failed | Self::Unknown => 5,
            Self::Conflict => 6,
            Self::Interrupted => 130,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Self::Usage => "invalid_usage",
            Self::Denied => "denied",
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
            Self::Unknown => "unknown_outcome",
            Self::Conflict => "conflict",
            Self::Interrupted => "interrupted",
        }
    }
}
pub struct Request<'a> {
    pub identity: NonZeroU64,
    pub workspace: &'a str,
    pub command: Command<'a>,
    pub mode: Mode,
    pub wait: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Queued,
    Committed,
    Completed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub state: State,
    pub revision: u64,
    pub effect: Option<NonZeroU64>,
}
pub trait Gateway {
    fn connect(&mut self) -> Result<(), Failure>;
    fn submit(&mut self, request: Request<'_>) -> Result<Receipt, Failure>;
}
pub fn prepare<'a>(
    args: &[&'a str],
    budget: usize,
    workspace: &'a str,
    identity: NonZeroU64,
) -> Result<Request<'a>, Failure> {
    let parsed = arguments::parse(args, budget).map_err(|_| Failure::Usage)?;
    let selected = parsed.options.workspace.unwrap_or(workspace);
    if selected.trim().is_empty() {
        return Err(Failure::Usage);
    }
    let rev = parsed.options.expected_revision;
    let mode = match (&parsed.command, rev) {
        (
            Command::Doctor
            | Command::Status
            | Command::Inspect(..)
            | Command::Instructions(..)
            | Command::Review(..)
            | Command::Assignment(Assignment::Status, _)
            | Command::Agents
            | Command::Agent(_)
            | Command::Model(Model::Search, _)
            | Command::Workflow(Workflow::Validate, _)
            | Command::Search(..)
            | Command::Audit(_)
            | Command::Permissions(_)
            | Command::Nodes
            | Command::MeshStatus,
            None,
        ) => Mode::Read,
        (
            Command::Init(_)
            | Command::Clone(_)
            | Command::Create(_)
            | Command::Model(Model::Import | Model::Download, _)
            | Command::Workflow(Workflow::Run, _)
            | Command::Export(..)
            | Command::Start
            | Command::Join(_),
            None,
        ) => Mode::Create,
        (
            Command::Index(..)
            | Command::Assignment(
                Assignment::Plan
                | Assignment::Run
                | Assignment::Pause
                | Assignment::Resume
                | Assignment::Cancel
                | Assignment::Verify,
                _,
            )
            | Command::Configure(..)
            | Command::Model(Model::Load | Model::Unload | Model::Benchmark, _)
            | Command::Workflow(Workflow::Replay, _)
            | Command::Purge(_)
            | Command::Revoke(_)
            | Command::Stop,
            Some(n),
        ) => Mode::Change(n),
        _ => return Err(Failure::Usage),
    };
    Ok(Request {
        identity,
        workspace: selected,
        command: parsed.command,
        mode,
        wait: parsed.options.wait,
    })
}
// Only bounded integer fields and static vocabulary reach the stream.
pub fn render(
    target: &mut dyn Write,
    scratch: &mut [u8],
    json: bool,
    id: NonZeroU64,
    result: Result<Receipt, Failure>,
) -> io::Result<()> {
    let mut buf = io::Cursor::new(&mut *scratch);
    match result {
        Ok(receipt) => {
            let state = match receipt.state {
                State::Queued => "queued",
                State::Committed => "committed",
                State::Completed => "completed",
            };
            if json {
                write!(buf,"{{\"result_type\":\"status\",\"request_id\":\"{id}\",\"state\":\"{state}\",\"revision\":\"{}\"",receipt.revision)?;
                if let Some(effect) = receipt.effect {
                    write!(buf, ",\"effect_receipt\":\"{effect}\"")?
                }
                writeln!(buf, "}}")?
            } else {
                writeln!(buf, "{id} {state} {}", receipt.revision)?
            }
        }
        Err(error) => {
            let code = error.code();
            if json {
                writeln!(buf,"{{\"code\":\"{code}\",\"request_id\":\"{id}\",\"summary\":\"{code}\",\"retryable\":false}}")?
            } else {
                writeln!(buf, "{id} {code}")?
            }
        }
    }
    let used = usize::try_from(buf.position()).map_err(io::Error::other)?;
    target.write_all(&scratch[..used])?;
    target.flush()
}
pub struct Streams<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    pub scratch: &'a mut [u8],
}
pub fn invoke(
    args: &[&str],
    budget: usize,
    workspace: &str,
    id: NonZeroU64,
    gateway: &mut dyn Gateway,
    streams: Streams<'_>,
) -> u8 {
    let json = args.contains(&"--json");
    let result = prepare(args, budget, workspace, id).and_then(|request| {
        gateway.connect()?;
        gateway.submit(request)
    });
    let dst = if !json && result.is_err() {
        streams.err
    } else {
        streams.out
    };
    if render(dst, streams.scratch, json, id, result).is_err() {
        return Failure::Failed.exit();
    }
    result.map_or_else(Failure::exit, |_| 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        connects: u32,
        calls: u32,
        down: bool,
        denied: bool,
        lost: bool,
        current: u64,
    }
    impl Gateway for Fake {
        fn connect(&mut self) -> Result<(), Failure> {
            self.connects += 1;
            if self.down {
                Err(Failure::Unavailable)
            } else {
                Ok(())
            }
        }
        fn submit(&mut self, r: Request<'_>) -> Result<Receipt, Failure> {
            self.calls += 1;
            if self.denied || r.workspace != "local" {
                return Err(Failure::Denied);
            }
            if let Mode::Change(n) = r.mode {
                if self.current != n {
                    return Err(Failure::Conflict);
                }
            }
            if r.mode != Mode::Read {
                self.current = self.current.checked_add(1).ok_or(Failure::Failed)?
            }
            if self.lost {
                return Err(Failure::Unknown);
            }
            Ok(Receipt {
                state: if r.mode == Mode::Read {
                    State::Completed
                } else {
                    State::Committed
                },
                revision: self.current,
                effect: None,
            })
        }
    }
    fn call(line: &str, g: &mut Fake) -> (u8, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = invoke(
            &line.split_whitespace().collect::<Vec<_>>(),
            1024,
            "local",
            NonZeroU64::MIN,
            g,
            Streams {
                out: &mut out,
                err: &mut err,
                scratch: &mut [0; 256],
            },
        );
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }
    #[test]
    fn all_routes() {
        let groups=[
 (Mode::Read,"doctor|status|repo inspect R --revision main|repo instructions R --revision main --path P|repo review R --revision main|assignment status A|agent list|agent inspect A|model search M|workflow validate F|memory search Q --scope S|security audit --scope S|security permissions --scope S|mesh nodes|mesh status"),
 (Mode::Create,"init|repo clone S|assignment create --file F|model import M|model download M|workflow run F|memory export --scope S --output P|server start|mesh join REF"),
 (Mode::Change(0),"repo index R --revision main|assignment plan A|assignment run A|assignment pause A|assignment resume A|assignment cancel A|assignment verify A|agent configure A --file M|model load M|model unload M|model benchmark M|workflow replay E|memory purge --scope S|security revoke G|server stop")];
        let mut count = 0;
        for (expected, lines) in groups {
            for line in lines.split('|') {
                let mut args: Vec<_> = line.split_whitespace().collect();
                let plain = prepare(&args, 1024, "local", NonZeroU64::MIN);
                if expected == Mode::Change(0) {
                    assert!(matches!(plain, Err(Failure::Usage)))
                } else {
                    assert_eq!(plain.unwrap().mode, expected)
                }
                args.extend(["--expected-revision", "0"]);
                let with_revision = prepare(&args, 1024, "local", NonZeroU64::MIN);
                if expected == Mode::Change(0) {
                    assert_eq!(with_revision.unwrap().mode, expected)
                } else {
                    assert!(matches!(with_revision, Err(Failure::Usage)))
                }
                count += 1;
            }
        }
        assert_eq!(count, 39)
    }
    #[test]
    fn no_implicit_retry() {
        let mut g = Fake::default();
        assert_eq!(call("assignment run A", &mut g).0, 2);
        assert_eq!(g.connects, 0);
        g.down = true;
        assert_eq!(call("doctor", &mut g).0, 4);
        assert_eq!(g.calls, 0);
        g.down = false;
        g.denied = true;
        let args = "assignment run PRIVATE --expected-revision 1 --json";
        let (code, out, err) = call(args, &mut g);
        assert_eq!(code, 3);
        assert!(!out.contains("PRIVATE"));
        assert!(err.is_empty());
        g.denied = false;
        assert_eq!(call(args, &mut g).0, 6);
        assert_eq!(g.current, 0);
        g.lost = true;
        let (code, out, err) = call(
            "assignment run PRIVATE --expected-revision 0 --json",
            &mut g,
        );
        assert_eq!(code, 5);
        assert_eq!(g.calls, 3);
        assert_eq!(g.current, 1);
        assert!(err.is_empty());
        assert_eq!(out,"{\"code\":\"unknown_outcome\",\"request_id\":\"1\",\"summary\":\"unknown_outcome\",\"retryable\":false}\n");
    }
    #[test]
    fn streams() {
        let mut g = Fake::default();
        let (code, out, err) = call("init --json", &mut g);
        assert_eq!(code, 0);
        assert_eq!(out,"{\"result_type\":\"status\",\"request_id\":\"1\",\"state\":\"committed\",\"revision\":\"1\"}\n");
        assert!(err.is_empty());
        let (code, out, err) = call("doctor --workspace PRIVATE", &mut g);
        assert_eq!(code, 3);
        assert!(out.is_empty());
        assert_eq!(err, "1 denied\n");
    }
    struct Fault {
        left: usize,
        writes: usize,
    }
    impl Write for Fault {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            let n = self.left.min(b.len());
            self.left -= n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("flush"))
        }
    }
    #[test]
    fn output_failure() {
        for (cap, space, writes) in [(256, 3, 2), (256, 512, 1), (1, 512, 0)] {
            let mut sink = Fault {
                left: space,
                writes: 0,
            };
            let mut g = Fake::default();
            let code = invoke(
                &["init", "--json"],
                128,
                "local",
                NonZeroU64::MIN,
                &mut g,
                Streams {
                    out: &mut sink,
                    err: &mut Vec::new(),
                    scratch: &mut vec![0; cap],
                },
            );
            assert_eq!((code, g.current, g.calls, sink.writes), (5, 1, 1, writes))
        }
    }
}

#[cfg(test)]
mod adapters;
