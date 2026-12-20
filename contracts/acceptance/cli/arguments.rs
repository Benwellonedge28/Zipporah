//! A borrowed, side-effect-free grammar for the CLI contract. No filesystem or gateway access.
#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    TooLarge,
    Duplicate,
    Missing,
    Unknown,
    Invalid,
}
#[derive(PartialEq, Eq)]
pub enum Command<'a> {
    Init(Option<&'a str>),
    Doctor,
    Status,
    Clone(&'a str),
    Inspect(&'a str, &'a str),
    Index(&'a str, &'a str),
    Instructions(&'a str, &'a str, &'a str),
    Review(&'a str, &'a str),
    Create(&'a str),
    Assignment(Assignment, &'a str),
    Agents,
    Agent(&'a str),
    Configure(&'a str, &'a str),
    Model(Model, &'a str),
    Workflow(Workflow, &'a str),
    Search(&'a str, &'a str),
    Export(&'a str, &'a str),
    Purge(&'a str),
    Audit(&'a str),
    Permissions(&'a str),
    Revoke(&'a str),
    Start,
    Stop,
    Join(&'a str),
    Nodes,
    MeshStatus,
}
#[derive(PartialEq, Eq)]
pub enum Assignment {
    Plan,
    Run,
    Pause,
    Resume,
    Cancel,
    Status,
    Verify,
}
#[derive(PartialEq, Eq)]
pub enum Model {
    Search,
    Download,
    Import,
    Load,
    Unload,
    Benchmark,
}
#[derive(PartialEq, Eq)]
pub enum Workflow {
    Validate,
    Run,
    Replay,
}
#[derive(Default, PartialEq, Eq)]
pub struct Options<'a> {
    pub workspace: Option<&'a str>,
    pub expected_revision: Option<u64>,
    pub json: bool,
    pub wait: bool,
}
pub struct Invocation<'a> {
    pub command: Command<'a>,
    pub options: Options<'a>,
}
fn once<T>(slot: &mut Option<T>, value: T) -> Result<(), Usage> {
    if slot.is_some() {
        return Err(Usage::Duplicate);
    }
    *slot = Some(value);
    Ok(())
}
pub fn parse<'a>(args: &[&'a str], budget: usize) -> Result<Invocation<'a>, Usage> {
    use Usage::*;
    let mut left = budget;
    for a in args {
        left = left
            .checked_sub(a.len())
            .and_then(|n| n.checked_sub(1))
            .ok_or(TooLarge)?
    }
    if args.iter().any(|a| a.is_empty() || a.contains('\0')) {
        return Err(Invalid);
    }
    let mut positional = [""; 3];
    let mut count = 0;
    let mut opts = Options::default();
    let (mut profile, mut revision, mut path, mut file, mut scope, mut output) =
        (None, None, None, None, None, None);
    let mut it = args.iter().copied();
    while let Some(a) = it.next() {
        match a {
            "--json" if !opts.json => opts.json = true,
            "--wait" if !opts.wait => opts.wait = true,
            "--json" | "--wait" => return Err(Duplicate),
            "--workspace"
            | "--expected-revision"
            | "--profile"
            | "--revision"
            | "--path"
            | "--file"
            | "--scope"
            | "--output" => {
                let v = it.next().filter(|v| !v.starts_with("--")).ok_or(Missing)?;
                match a {
                    "--workspace" => once(&mut opts.workspace, v)?,
                    "--expected-revision" => {
                        if !v.bytes().all(|b| b.is_ascii_digit()) {
                            return Err(Invalid);
                        }
                        once(&mut opts.expected_revision, v.parse().map_err(|_| Invalid)?)?
                    }
                    "--profile" => once(&mut profile, v)?,
                    "--revision" => once(&mut revision, v)?,
                    "--path" => once(&mut path, v)?,
                    "--file" => once(&mut file, v)?,
                    "--scope" if v.trim().is_empty() => return Err(Invalid),
                    "--scope" => once(&mut scope, v)?,
                    _ => once(&mut output, v)?,
                }
            }
            _ if a.starts_with('-') => return Err(Unknown),
            _ => {
                *positional.get_mut(count).ok_or(Invalid)? = a;
                count += 1;
            }
        }
    }
    let required = |slot: &mut Option<&'a str>| slot.take().ok_or(Missing);
    let command = match &positional[..count] {
        ["init"] => Command::Init(profile.take()),
        ["doctor"] => Command::Doctor,
        ["status"] => Command::Status,
        ["repo", "clone", source] => Command::Clone(source),
        ["repo", "inspect", id] => Command::Inspect(id, required(&mut revision)?),
        ["repo", "index", id] => Command::Index(id, required(&mut revision)?),
        ["repo", "review", id] => Command::Review(id, required(&mut revision)?),
        ["repo", "instructions", id] => {
            Command::Instructions(id, required(&mut revision)?, required(&mut path)?)
        }
        ["assignment", "create"] => Command::Create(required(&mut file)?),
        ["assignment", verb, id] => Command::Assignment(
            match *verb {
                "plan" => Assignment::Plan,
                "run" => Assignment::Run,
                "pause" => Assignment::Pause,
                "resume" => Assignment::Resume,
                "cancel" => Assignment::Cancel,
                "status" => Assignment::Status,
                "verify" => Assignment::Verify,
                _ => return Err(Unknown),
            },
            id,
        ),
        ["agent", "list"] => Command::Agents,
        ["agent", "inspect", id] => Command::Agent(id),
        ["agent", "configure", id] => Command::Configure(id, required(&mut file)?),
        ["model", verb, id] => Command::Model(
            match *verb {
                "search" => Model::Search,
                "download" => Model::Download,
                "import" => Model::Import,
                "load" => Model::Load,
                "unload" => Model::Unload,
                "benchmark" => Model::Benchmark,
                _ => return Err(Unknown),
            },
            id,
        ),
        ["workflow", verb, id] => Command::Workflow(
            match *verb {
                "validate" => Workflow::Validate,
                "run" => Workflow::Run,
                "replay" => Workflow::Replay,
                _ => return Err(Unknown),
            },
            id,
        ),
        ["memory", "search", query] => Command::Search(query, required(&mut scope)?),
        ["memory", "export"] => Command::Export(required(&mut scope)?, required(&mut output)?),
        ["memory", "purge"] => Command::Purge(required(&mut scope)?),
        ["security", "audit"] => Command::Audit(required(&mut scope)?),
        ["security", "permissions"] => Command::Permissions(required(&mut scope)?),
        ["security", "revoke", id] => Command::Revoke(id),
        ["server", "start"] => Command::Start,
        ["server", "stop"] => Command::Stop,
        ["mesh", "join", id] => Command::Join(id),
        ["mesh", "nodes"] => Command::Nodes,
        ["mesh", "status"] => Command::MeshStatus,
        _ => return Err(Unknown),
    };
    if [profile, revision, path, file, scope, output]
        .iter()
        .any(Option::is_some)
    {
        return Err(Invalid);
    }
    if opts.wait
        && !matches!(
            command,
            Command::Assignment(Assignment::Run, _) | Command::Workflow(Workflow::Run, _)
        )
    {
        return Err(Invalid);
    }
    Ok(Invocation {
        command,
        options: opts,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_families() {
        for line in [
            "init",
            "init --profile lightweight",
            "doctor",
            "status",
            "repo clone source",
            "repo inspect R --revision rev",
            "repo index R --revision rev",
            "repo instructions R --revision rev --path p",
            "repo review R --revision rev",
            "assignment create --file plan",
            "assignment plan A",
            "assignment run A --wait",
            "assignment pause A",
            "assignment resume A",
            "assignment cancel A",
            "assignment status A",
            "assignment verify A",
            "agent list",
            "agent inspect A",
            "agent configure A --file m",
            "model search q",
            "model download M",
            "model import m",
            "model load M",
            "model unload M",
            "model benchmark M",
            "workflow validate f",
            "workflow run f --wait",
            "workflow replay E",
            "memory search q --scope S",
            "memory export --scope S --output p",
            "memory purge --scope S",
            "security audit --scope S",
            "security permissions --scope S",
            "security revoke G",
            "server start",
            "server stop",
            "mesh join I",
            "mesh nodes",
            "mesh status",
        ] {
            let args: Vec<_> = line.split_ascii_whitespace().collect();
            assert!(parse(&args, line.len() + 1).is_ok(), "{line}");
            assert!(matches!(parse(&args, line.len()), Err(Usage::TooLarge)));
        }
    }
    #[test]
    fn reject() {
        for line in [
            "",
            "--json --json doctor",
            "doctor --profile x",
            "repo inspect R",
            "repo instructions R --path x",
            "memory export --scope S",
            "agent configure A --file --json",
            "mesh join",
            "workflow replay",
            "assignment run A --expected-revision 18446744073709551616",
            "assignment run A --expected-revision -1",
            "server stop --wait",
            "doctor --unknown",
            "init --profile a --profile b",
            "--workspace x --workspace y status",
            "model search q extra",
            "security audit --scope S --scope T",
            "assignment run A --wait --wait",
        ] {
            assert!(
                parse(&line.split_ascii_whitespace().collect::<Vec<_>>(), 512).is_err(),
                "{line}"
            )
        }
    }
    #[test]
    fn literal() {
        let r = parse(
            &[
                "--workspace",
                "W",
                "repo",
                "instructions",
                "R",
                "--path",
                "a b",
                "--revision",
                "rev",
                "--json",
            ],
            100,
        )
        .unwrap();
        assert!(matches!(
            r.command,
            Command::Instructions("R", "rev", "a b")
        ));
        assert!(r.options.json);
        assert_eq!(r.options.workspace, Some("W"));
        let r = parse(
            &[
                "assignment",
                "run",
                "A",
                "--expected-revision",
                "18446744073709551615",
            ],
            100,
        )
        .unwrap();
        assert_eq!(r.options.expected_revision, Some(u64::MAX));
    }
}
