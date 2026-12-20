//! Test-only receiving adapters. No persistent schema is assigned by this file.
#![forbid(unsafe_code)]
use foundation::{
    contracts::compatibility::negotiate,
    prelude::{Digest, IdKind, Identifier},
    provenance::Provenance,
    types::{duration::DurationMillis, timestamp::Timestamp, version::Version},
};

fn year_start(y: i64) -> i64 {
    let n = y - 1;
    n * 365 + n / 4 - n / 100 + n / 400 - 719162
}
fn months(y: i64) -> [i64; 12] {
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    [
        31,
        28 + i64::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ]
}
fn encode(t: Timestamp) -> String {
    let (s, n) = t.unix_parts();
    let days = s.div_euclid(86400);
    let rem = s.rem_euclid(86400);
    let (mut lo, mut hi) = (1, 10000);
    while hi - lo > 1 {
        let mid = (hi + lo) / 2;
        if year_start(mid) <= days {
            lo = mid
        } else {
            hi = mid
        }
    }
    let mut day = days - year_start(lo);
    let mut month = 1;
    for len in months(lo) {
        if day < len {
            break;
        }
        day -= len;
        month += 1
    }
    format!(
        "{lo:04}-{month:02}-{:02}T{:02}:{:02}:{:02}.{n:09}Z",
        day + 1,
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}
fn decode(s: &str) -> Option<Timestamp> {
    if s.len() != 30 || !s.is_ascii() {
        return None;
    }
    let part = |i, j| s.get(i..j)?.parse::<i64>().ok();
    let (y, m, d, h, min, sec) = (
        part(0, 4)?,
        part(5, 7)?,
        part(8, 10)?,
        part(11, 13)?,
        part(14, 16)?,
        part(17, 19)?,
    );
    if !(1..=9999).contains(&y) || !(1..=12).contains(&m) {
        return None;
    }
    let days = year_start(y) + months(y)[..m as usize - 1].iter().sum::<i64>() + d - 1;
    let t = Timestamp::from_unix_parts(
        days * 86400 + h * 3600 + min * 60 + sec,
        s[20..29].parse().ok()?,
    )
    .ok()?;
    (encode(t) == s).then_some(t)
}
#[test]
fn utc() {
    for (s, n, text) in [
        (-1, 999999999, "1969-12-31T23:59:59.999999999Z"),
        (-62135596800, 0, "0001-01-01T00:00:00.000000000Z"),
        (253402300799, 999999999, "9999-12-31T23:59:59.999999999Z"),
        (951782400, 0, "2000-02-29T00:00:00.000000000Z"),
    ] {
        let t = Timestamp::from_unix_parts(s, n).unwrap();
        assert_eq!(encode(t), text);
        assert_eq!(decode(text), Some(t))
    }
    for s in [
        "1900-02-29T00:00:00.000000000Z",
        "2000-01-01T00:00:60.000000000Z",
        "0000-01-01T00:00:00.000000000Z",
    ] {
        assert!(decode(s).is_none())
    }
}
fn duration_json(value: DurationMillis) -> String {
    format!("\"{}\"", value.get())
}
fn read_json(s: &str) -> Option<DurationMillis> {
    if !(3..=22).contains(&s.len()) {
        return None;
    }
    let v = DurationMillis::new(s.strip_prefix('"')?.strip_suffix('"')?.parse().ok()?);
    (duration_json(v) == s).then_some(v)
}
#[test]
fn duration() {
    for (n, text) in [
        (0, "\"0\""),
        (9007199254740993, "\"9007199254740993\""),
        (u64::MAX, "\"18446744073709551615\""),
    ] {
        let v = DurationMillis::new(n);
        assert_eq!(duration_json(v), text);
        assert_eq!(read_json(text), Some(v))
    }
    for bad in [
        "1",
        "\"01\"",
        "\"+1\"",
        "\"1.0\"",
        "\"18446744073709551616\"",
    ] {
        assert!(read_json(bad).is_none())
    }
}
// Fixed repository-only example: UUID, tagged digest, UTC. No general IdKind tags.
fn write_record(p: &Provenance) -> Option<String> {
    if p.source.kind() != IdKind::Repository {
        return None;
    }
    let mut digest = [0; 71];
    p.revision_digest.write_tagged(&mut digest);
    Some(format!(
        "{}|{}|{}",
        p.source.as_uuid(),
        std::str::from_utf8(&digest).ok()?,
        encode(p.observed_at)
    ))
}
fn verify_record(s: &str, candidate: Digest) -> Option<Provenance> {
    if s.len() != 139 {
        return None;
    }
    let mut fields = s.split('|');
    let source = Identifier::parse(IdKind::Repository, fields.next()?).ok()?;
    let revision_digest = Digest::parse(fields.next()?).ok()?;
    let observed_at = decode(fields.next()?)?;
    if fields.next().is_some() || candidate != revision_digest {
        return None;
    }
    Some(Provenance {
        source,
        revision_digest,
        observed_at,
    })
}
#[test]
fn records() {
    let source =
        Identifier::parse(IdKind::Repository, "f085e513-c740-416b-d33d-26758ead6d0c").unwrap();
    let revision_digest = Digest::from_sha256([1; 32]);
    for n in [0, 1] {
        let observed_at = Timestamp::from_unix_parts(n, 0).unwrap();
        let p = Provenance {
            source,
            revision_digest,
            observed_at,
        };
        let wire = write_record(&p).unwrap();
        let got = verify_record(&wire, revision_digest).unwrap();
        assert_eq!(
            (got.source, got.revision_digest, got.observed_at),
            (source, revision_digest, observed_at)
        );
        assert!(verify_record(&wire, Digest::from_sha256([2; 32])).is_none());
        assert!(verify_record(&(wire + "|"), revision_digest).is_none())
    }
}
fn dispatch(local: Version, peer: Version, feature_minor: u16, provider: impl FnOnce()) -> bool {
    if negotiate(local, peer).is_some_and(|v| v.minor >= feature_minor) {
        provider();
        true
    } else {
        false
    }
}
#[test]
fn adapter() {
    let a = Version::parse("1.4.9").unwrap();
    let b = Version::parse("1.2.0").unwrap();
    let mut calls = 0;
    for (x, y) in [(a, b), (b, a)] {
        assert!(!dispatch(x, y, 3, || calls += 1))
    }
    assert_eq!(calls, 0);
    assert!(dispatch(a, b, 2, || calls += 1));
    assert_eq!(calls, 1);
}
#[test]
fn corpus() {
    let mut seed = 0x5eed_u64;
    let mut invalid = 0;
    let mut accepted = 0;
    for base in [
        "f085e513-c740-416b-d33d-26758ead6d0c",
        "00000000-0000-0000-0000-000000000001",
        "ffffffff-ffff-ffff-ffff-ffffffffffff",
        "00000000-0000-0000-0000-000000000000",
    ] {
        for _ in 0..4096 {
            let mut raw = base.as_bytes().to_vec();
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let i = (seed >> 32) as usize % 36;
            raw[i] = (seed >> 56) as u8;
            let Ok(s) = std::str::from_utf8(&raw) else {
                invalid += 1;
                continue;
            };
            let want = uuid::Uuid::parse_str(s)
                .ok()
                .filter(|u| !u.is_nil() && u.to_string() == s);
            let actual = Identifier::parse(IdKind::Repository, s)
                .ok()
                .map(|id| *id.as_uuid());
            assert_eq!(actual, want);
            accepted += usize::from(actual.is_some())
        }
    }
    assert!(invalid > 0 && accepted > 0)
}
