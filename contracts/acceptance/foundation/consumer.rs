#![forbid(unsafe_code)]
use foundation::{
    contracts::{
        capability::CapabilityDescriptor, compatibility::negotiate, component::ComponentDescriptor,
        lifecycle::Phase,
    },
    identity::{
        generation::{generate, UuidSource},
        namespace,
    },
    prelude::{Digest, FoundationError, IdKind, Identifier, Limit, Result, Usage},
    provenance::Provenance,
    types::{
        bounded::BoundedBytes, duration::DurationMillis, quantity::Quantity, timestamp::Timestamp,
        version::Version,
    },
    validation::{constraints::U64Range, invariant::require},
};
use uuid::Uuid;
use FoundationError::*;
fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed
}
#[test]
fn error_and_result() {
    fn pass(v: Result<u32>) -> Result<u32> {
        v
    }
    fn traits<T: std::error::Error + Copy + Eq + Send + Sync>() {}
    traits::<FoundationError>();
    assert_eq!(pass(Ok(7)), Ok(7));
    for (e, s) in [
        (InvalidIdentifier, "invalid_identifier"),
        (NilIdentifier, "nil_identifier"),
        (InvalidDigestEncoding, "invalid_digest_encoding"),
        (UnsupportedDigestAlgorithm, "unsupported_digest_algorithm"),
        (LimitExceeded, "limit_exceeded"),
        (QuantityOverflow, "quantity_overflow"),
        (Cancelled, "cancelled"),
        (ObserverLimit, "observer_limit"),
        (AllocationFailed, "allocation_failed"),
        (SynchronizationFailed, "synchronization_failed"),
    ] {
        assert_eq!(pass(Err(e)), Err(e));
        assert_eq!(e.code(), s);
        assert_eq!(e.to_string(), s);
        assert_eq!(require(false, e), Err(e));
        assert_eq!(require(true, e), Ok(()))
    }
    let e = Identifier::parse(IdKind::Task, "CANDIDATE_CANARY").unwrap_err();
    let d = Digest::parse("sha256:CANDIDATE_CANARY").unwrap_err();
    assert_ne!(e, d);
    assert!(!format!("{e:?}{e}{d:?}{d}").contains("CANDIDATE_CANARY"));
}
#[test]
fn namespace_and_budget() {
    for (s, n, e) in [
        ("api.v1", 5, LimitExceeded),
        ("api.", 4, InvalidIdentifier),
        ("A", 1, InvalidIdentifier),
        ("", 0, InvalidIdentifier),
        ("..", 1, LimitExceeded),
        ("ab_c", 4, InvalidIdentifier),
        ("9api", 4, InvalidIdentifier),
        ("api.1v", 6, InvalidIdentifier),
        ("api..v1", 7, InvalidIdentifier),
        ("api.é", 5, LimitExceeded),
        ("api.é", 6, InvalidIdentifier),
    ] {
        assert_eq!(namespace::parse(s, Limit::inclusive(n)).err(), Some(e))
    }
    assert_eq!(
        namespace::parse("api.v1", Limit::inclusive(6))
            .unwrap()
            .as_str(),
        "api.v1"
    );
    for n in [2, 0] {
        let bytes = &[0, 255][..n];
        let v = BoundedBytes::try_copy(bytes, Limit::inclusive(n as u64)).unwrap();
        assert_eq!(v.as_slice(), bytes);
        assert_eq!(v.into_vec(), bytes)
    }
    assert_eq!(
        BoundedBytes::try_copy(&[0, 255], Limit::inclusive(1)).err(),
        Some(LimitExceeded)
    );
}
#[test]
fn limits() {
    assert!(Limit::inclusive(0).check(0).is_ok());
    for n in [0, 3, u64::MAX - 1] {
        let bound = Limit::inclusive(n);
        assert_eq!(Usage::new(bound, n + 1), Err(LimitExceeded));
        let mut full = Usage::new(bound, n).unwrap();
        assert_eq!(full.remaining(), 0);
        assert_eq!(full.charge(0), Ok(()));
        assert_eq!(full.remaining(), 0);
    }
    for bound in [3, 4, u64::MAX] {
        let mut u = Usage::new(Limit::inclusive(bound), 0).unwrap();
        u.charge(bound.min(3)).unwrap();
        if bound == u64::MAX {
            u.charge(bound - 3).unwrap()
        }
        let before = u;
        let result = u.charge(1);
        if bound == 4 {
            assert!(result.is_ok())
        } else {
            assert_eq!(
                result,
                Err(if bound == 3 {
                    LimitExceeded
                } else {
                    QuantityOverflow
                })
            );
            assert_eq!(before, u)
        }
    }
    let mut seed = 17;
    for _ in 0..1024 {
        let cap = next(&mut seed);
        let mut u = Usage::new(Limit::inclusive(cap), 0).unwrap();
        let mut total = 0u128;
        for _ in 0..32 {
            let x = next(&mut seed);
            let sum = total + x as u128;
            let want = if sum > u64::MAX as u128 {
                Err(QuantityOverflow)
            } else if sum > cap as u128 {
                Err(LimitExceeded)
            } else {
                total = sum;
                Ok(())
            };
            assert_eq!(u.charge(x), want);
            assert_eq!(u.remaining(), cap - total as u64)
        }
    }
}
#[test]
fn validation() {
    assert_eq!(U64Range::new(8, 7).err(), Some(LimitExceeded));
    let interval = U64Range::new(3, 8).unwrap();
    for n in 0..=10 {
        let expected = if (3..=8).contains(&n) {
            Ok(())
        } else {
            Err(LimitExceeded)
        };
        assert_eq!(interval.check(n), expected);
    }
    let r = U64Range::new(7, 7).unwrap();
    for n in 6..=8 {
        assert_eq!(r.check(n).is_ok(), n == 7)
    }
    assert!(U64Range::new(u64::MAX, u64::MAX)
        .unwrap()
        .check(u64::MAX)
        .is_ok());
}
#[test]
fn quantities() {
    struct Bytes;
    type Q = Quantity<Bytes>;
    for (a, b) in [
        (0, 0),
        (3, 4),
        (u64::MAX - 1, 1),
        (1, u64::MAX - 1),
        (0, u64::MAX),
    ] {
        let exact = a + b;
        assert_eq!(Q::new(a).checked_add(Q::new(b)).map(|q| q.get()), Ok(exact));
        assert_eq!(
            DurationMillis::new(a)
                .checked_add(DurationMillis::new(b))
                .map(|d| d.get()),
            Ok(exact)
        );
    }
    assert_eq!(Q::new(3).checked_add(Q::new(4)).unwrap().get(), 7);
    assert_eq!(
        Q::new(u64::MAX).checked_add(Q::new(1)).err(),
        Some(QuantityOverflow)
    );
    for n in [0, 9007199254740993, u64::MAX] {
        let d = DurationMillis::new(n);
        assert_eq!(d.as_std().as_millis(), n as u128);
        let encoded = format!("\"{}\"", d.get());
        assert_eq!(encoded.trim_matches('"').parse::<u64>(), Ok(n))
    }
    assert_eq!(
        DurationMillis::new(u64::MAX).checked_add(DurationMillis::new(1)),
        Err(QuantityOverflow)
    );
}
#[test]
fn time() {
    for (s, n) in [
        (-1, 999999999),
        (-62135596800, 0),
        (253402300799, 999999999),
    ] {
        assert_eq!(
            Timestamp::from_unix_parts(s, n).unwrap().unix_parts(),
            (s, n)
        )
    }
    for (s, n) in [(-62135596801, 0), (253402300800, 0), (0, 1000000000)] {
        assert_eq!(Timestamp::from_unix_parts(s, n), Err(LimitExceeded))
    }
}
fn version(s: &str) -> Version {
    Version::parse(s).unwrap()
}
#[test]
fn versions() {
    for s in ["0.0.0", "65535.0.1"] {
        version(s);
    }
    assert_eq!(Version::parse("65536.0.1"), Err(QuantityOverflow));
    for s in ["01.1.1", "1.1.1-beta", "65536.1.bad", "1.2.3.4", "1..2"] {
        assert_eq!(Version::parse(s), Err(InvalidIdentifier))
    }
    assert!(version("1.9.9") < version("2.0.0"));
    for (a, b) in [("1.2.0", "1.4.9"), ("1.4.9", "1.2.0")] {
        let v = negotiate(version(a), version(b)).unwrap();
        assert_eq!((v.major, v.minor), (1, 2));
        assert!(v.minor < 3)
    }
    assert!(negotiate(version("1.4.9"), version("2.4.9")).is_none())
}
#[test]
fn capabilities() {
    let ns = |s| namespace::parse(s, Limit::inclusive(32)).unwrap();
    let name = ns("artifact.read");
    let offer = CapabilityDescriptor {
        name: &name,
        version: version("1.2.1"),
    };
    for (s, v, want) in [
        ("artifact.read", "1.1.99", true),
        ("artifact.read", "1.2.9", true),
        ("artifact.read", "1.3.0", false),
        ("artifact.read", "2.0.0", false),
        ("artifact.write", "1.1.0", false),
    ] {
        assert_eq!(
            offer.supports(&CapabilityDescriptor {
                name: &ns(s),
                version: version(v)
            }),
            want
        )
    }
    let c = ComponentDescriptor {
        id: &name,
        version: offer.version,
        capabilities: &[offer],
    };
    assert_eq!(c.capabilities.len(), 1);
    use Phase::*;
    assert_eq!(
        [Created, Ready, Running, Draining, Stopped, Failed].map(|s| s.is_terminal()),
        [false, false, false, false, true, true]
    )
}
#[test]
fn generation() {
    struct Source(usize, Result<Uuid>);
    impl UuidSource for Source {
        fn next_uuid(&mut self) -> Result<Uuid> {
            self.0 += 1;
            self.1
        }
    }
    use IdKind::*;
    for kind in [
        Principal, Workspace, Repository, Assignment, Task, Event, Artifact, Device,
    ] {
        for value in [
            Ok(Uuid::from_u128(1)),
            Ok(Uuid::from_u128(u128::MAX)),
            Ok(Uuid::nil()),
            Err(Cancelled),
            Err(SynchronizationFailed),
        ] {
            let mut src = Source(0, value);
            let actual = generate(&mut src, kind);
            assert_eq!(src.0, 1);
            match value {
                Err(e) => assert_eq!(actual, Err(e)),
                Ok(id) if id.is_nil() => assert_eq!(actual, Err(NilIdentifier)),
                Ok(id) => {
                    let result = actual.unwrap();
                    assert_eq!(result.kind(), kind);
                    assert_eq!(result.as_uuid().as_bytes(), id.as_bytes());
                }
            }
        }
    }
}
#[test]
fn identifiers() {
    let s = "f085e513-c740-416b-d33d-26758ead6d0c";
    let parse = |s: &str| Identifier::parse(IdKind::Repository, s);
    let id = parse(s).unwrap();
    assert_eq!(id.kind(), IdKind::Repository);
    assert_eq!(id.as_uuid().as_u128(), 0xf085e513c740416bd33d26758ead6d0c);
    assert_eq!(id.as_uuid().to_string(), s);
    assert_eq!(parse(&id.as_uuid().to_string()), Ok(id));
    let other = Identifier::parse(IdKind::Workspace, s).unwrap();
    assert_eq!(std::collections::HashSet::from([id, other]).len(), 2);
    for bad in [s.to_uppercase(), s.replace('-', ""), format!("{s}x")] {
        assert_eq!(parse(&bad), Err(InvalidIdentifier))
    }
    assert_eq!(parse(&Uuid::nil().to_string()), Err(NilIdentifier));
    for i in 0..s.len() {
        for b in 0..=255 {
            let mut mutated = s.as_bytes().to_vec();
            mutated[i] = b;
            if let Ok(text) = std::str::from_utf8(&mutated) {
                if let Ok(value) = parse(text) {
                    assert_eq!(value.as_uuid().to_string(), text);
                    assert!(!value.as_uuid().is_nil())
                }
            }
        }
    }
}
#[test]
fn digest() {
    let hex = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let mut out = [0; 71];
    let s = format!("sha256:{hex}");
    let d = Digest::parse(&s).unwrap();
    assert_eq!(
        d.as_bytes(),
        &[
            0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
            0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
            0x78, 0x52, 0xb8, 0x55
        ]
    );
    d.write_tagged(&mut out);
    assert_eq!(out, s.as_bytes());
    for bad in [
        format!("sha256:{}", hex.to_uppercase()),
        s[..70].into(),
        format!("{s}0"),
        format!("{s}:"),
        "sha999:".into(),
        "a: b".into(),
    ] {
        assert_eq!(Digest::parse(&bad), Err(InvalidDigestEncoding))
    }
    assert_eq!(
        Digest::parse(&format!("sha999:{hex}")),
        Err(UnsupportedDigestAlgorithm)
    );
    let mut seed = 47;
    for _ in 0..4096 {
        let d = Digest::from_sha256(std::array::from_fn(|_| (next(&mut seed) >> 56) as u8));
        d.write_tagged(&mut out);
        assert_eq!(Digest::parse(std::str::from_utf8(&out).unwrap()), Ok(d))
    }
}
#[test]
fn provenance() {
    let source = Identifier::from_uuid(IdKind::Repository, Uuid::from_u128(1)).unwrap();
    for s in [0, 1] {
        let p = Provenance {
            source,
            revision_digest: Digest::from_sha256([1; 32]),
            observed_at: Timestamp::from_unix_parts(s, 0).unwrap(),
        };
        assert_eq!(p.source, source);
        assert_eq!(p.observed_at.unix_parts(), (s, 0));
        assert_ne!(p.revision_digest, Digest::from_sha256([2; 32]))
    }
}
