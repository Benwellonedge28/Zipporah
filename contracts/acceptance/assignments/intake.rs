//! Canonical fixture profile. The caller pins the complete workload manifest.
use super::{boundaries::*, *};

fn hex(s: &str) -> Result<Digest, AssignmentError> {
    if s.len() != 64
        || !s
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(InvalidSpec);
    }
    let mut raw = [0; 32];
    for (i, b) in raw.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| InvalidSpec)?;
    }
    Ok(Digest::from_sha256(raw))
}

pub fn parse<'a>(
    raw: &'a [u8],
    bound: u64,
    pinned: Digest,
    hash: impl FnOnce(&[u8]) -> Result<Digest, AssignmentError>,
    paths: &'a mut [&'a str],
    effects: &'a mut [Effect],
) -> Result<ValidatedSpec<'a>, AssignmentError> {
    let bytes = u64::try_from(raw.len()).map_err(|_| Overflow)?;
    if bytes > bound {
        return Err(BudgetUnavailable);
    }
    let source = std::str::from_utf8(raw).map_err(|_| InvalidSpec)?;
    if source.chars().any(|c| c.is_control() && c != '\n') {
        return Err(InvalidSpec);
    }
    let mut lines = source.strip_suffix('\n').ok_or(InvalidSpec)?.split('\n');
    let mut field = |key: &str| {
        lines
            .next()
            .and_then(|s| s.strip_prefix(key))
            .filter(|s| !s.is_empty())
            .ok_or(InvalidSpec)
    };
    if field("version=")? != "1" {
        return Err(InvalidSpec);
    }
    let id = |kind, s: &str| {
        let value = Identifier::parse(kind, s).map_err(|_| InvalidSpec)?;
        let mut buf = [0; 36];
        if value.as_uuid().hyphenated().encode_lower(&mut buf) != s {
            return Err(InvalidSpec);
        }
        Ok(value)
    };
    let workspace = id(IdKind::Workspace, field("workspace=")?)?;
    let owner = Some(id(IdKind::Principal, field("owner=")?)?);
    let repository = id(IdKind::Repository, field("repository=")?)?;
    let base = Some(hex(field("base=")?)?);
    let instructions = hex(field("instructions=")?)?;
    let policy = hex(field("policy=")?)?;
    let requirements = hex(field("requirements=")?)?;
    let n = field("budget=")?;
    if !n.bytes().all(|b| b.is_ascii_digit()) || n.starts_with('0') {
        return Err(InvalidSpec);
    }
    let budget = n.parse().map_err(|_| InvalidSpec)?;
    let destination = match field("destination=")? {
        "-" => None,
        s if s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) =>
        {
            Some(s)
        }
        _ => return Err(InvalidSpec),
    };
    let mut count = 0;
    let mut last = "";
    for name in field("effects=")?.split(',') {
        if name <= last {
            return Err(InvalidSpec);
        }
        last = name;
        let effect = match name {
            "draft" => Effect::Draft,
            "push" => Effect::Push,
            "read" => Effect::Read,
            "rename" => Effect::Rename,
            "write" => Effect::Write,
            _ => return Err(InvalidSpec),
        };
        *effects.get_mut(count).ok_or(BudgetUnavailable)? = effect;
        count += 1;
    }
    let effects = &effects[..count];
    if effects
        .iter()
        .any(|e| matches!(e, Effect::Draft | Effect::Push))
        != destination.is_some()
    {
        return Err(InvalidSpec);
    }
    let mut used = 0;
    last = "";
    for line in lines {
        let p = line.strip_prefix("path=").ok_or(InvalidSpec)?;
        if p <= last {
            return Err(InvalidSpec);
        }
        last = p;
        *paths.get_mut(used).ok_or(BudgetUnavailable)? = p;
        used += 1;
    }
    let validated = validate(
        Input {
            edition: 1,
            unknown_fields: false,
            bytes,
            workspace,
            owner,
            repository,
            base,
            instructions,
            policy,
            requirements,
            spec: pinned,
            paths: &paths[..used],
            effects,
            destination,
            budget,
        },
        bound,
    )?;
    if hash(raw)? != pinned {
        return Err(InvalidSpec);
    }
    Ok(validated)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> String {
        let id = "f085e513-c740-416b-d33d-26758ead6d0c";
        let h = "aa".repeat(32);
        format!("version=1\nworkspace={id}\nowner={id}\nrepository={id}\nbase={h}\ninstructions={h}\npolicy={h}\nrequirements={h}\nbudget=2\ndestination=-\neffects=read,write\npath=a\npath=b\n")
    }
    fn check(raw: &[u8], bound: u64) -> Result<(), AssignmentError> {
        parse(
            raw,
            bound,
            crate::sha(fixture().as_bytes()),
            |b| Ok(crate::sha(b)),
            &mut [""; 2],
            &mut [Effect::Read; 2],
        )
        .map(drop)
    }
    #[test]
    fn strict() {
        let s = fixture();
        check(s.as_bytes(), s.len() as u64).unwrap();
        assert_eq!(check(s.as_bytes(), 1), Err(BudgetUnavailable));
        assert_eq!(check(&[255], 512), Err(InvalidSpec));
        assert_eq!(
            check(format!("{s}path=c\n").as_bytes(), 1024),
            Err(BudgetUnavailable)
        );
        for (from, to) in [
            ("version=1", "version=2"),
            ("owner", "unknown"),
            ("budget=2", "budget=2\nbudget=3"),
            ("read,write", "read,read"),
            ("path=b", "path=a"),
            ("destination=-", "destination=remote"),
            ("budget=2", "budget=3"),
        ] {
            assert_eq!(
                check(s.replace(from, to).as_bytes(), 1024),
                Err(InvalidSpec)
            );
        }
    }
}
