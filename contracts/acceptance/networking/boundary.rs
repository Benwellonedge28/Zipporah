#![forbid(unsafe_code)]
include!(env!("GATE"));
use std::net::IpAddr;
use Failure::*;

#[derive(Default, Clone, Copy)]
struct Policy {
    offline: bool,
    local: bool,
    grant: Option<u8>,
}
impl Policy {
    fn check(&self, origin: Option<u8>) -> Result<(), Failure> {
        OfflineGate.preflight(self.offline, origin.is_some(), self.local)?;
        if origin.is_some() && self.grant != origin {
            return Err(NetworkDenied);
        }
        Ok(())
    }
}
#[derive(Default)]
struct Probe {
    trace: Vec<&'static str>,
}
impl Probe {
    fn request(
        &mut self,
        origin: Option<u8>,
        cached: bool,
        initial: Policy,
        live: Policy,
        addresses: &[IpAddr],
        peer: IpAddr,
    ) -> Result<(), Failure> {
        initial.check(origin)?;
        if origin.is_some() {
            if !cached {
                self.trace.push("dns")
            }
            if addresses.is_empty() || addresses.iter().any(|a| a.to_canonical() != APPROVED) {
                return Err(NetworkDenied);
            }
            live.check(origin)?;
            self.trace.push("connect");
            if peer != addresses[0] {
                return Err(EndpointChanged);
            }
        }
        live.check(origin)?;
        self.trace.push("handoff");
        Ok(())
    }
}
const APPROVED: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1));
const ONLINE: Policy = Policy {
    offline: false,
    local: false,
    grant: Some(1),
};
#[test]
fn offline_and_default_deny() {
    for cached in [false, true] {
        for policy in [
            Policy::default(),
            Policy {
                offline: true,
                local: true,
                ..ONLINE
            },
        ] {
            let mut probe = Probe::default();
            assert_eq!(
                probe.request(Some(1), cached, policy, policy, &[APPROVED], APPROVED),
                Err(if policy.offline {
                    Offline
                } else {
                    NetworkDenied
                })
            );
            assert!(probe.trace.is_empty());
        }
    }
}
#[test]
fn local_is_independent() {
    let yes = Policy {
        offline: true,
        local: true,
        grant: None,
    };
    let no = Policy {
        local: false,
        ..yes
    };
    for (start, end) in [(no, no), (yes, no), (no, yes)] {
        let mut p = Probe::default();
        assert_eq!(
            p.request(None, false, start, end, &[], APPROVED),
            Err(NetworkDenied)
        );
        assert!(p.trace.is_empty());
    }
    let mut p = Probe::default();
    p.request(None, false, yes, yes, &[], APPROVED).unwrap();
    assert_eq!(p.trace, ["handoff"]);
}
#[test]
fn changed_authority_and_redirect() {
    for end in [
        Policy::default(),
        Policy {
            offline: true,
            ..ONLINE
        },
    ] {
        let mut p = Probe::default();
        assert!(p
            .request(Some(1), false, ONLINE, end, &[APPROVED], APPROVED)
            .is_err());
        assert_eq!(p.trace, ["dns"]);
    }
    let mut p = Probe::default();
    p.request(Some(1), false, ONLINE, ONLINE, &[APPROVED], APPROVED)
        .unwrap();
    assert_eq!(
        p.request(Some(2), false, ONLINE, ONLINE, &[APPROVED], APPROVED),
        Err(NetworkDenied)
    );
    assert_eq!(p.trace, ["dns", "connect", "handoff"]);
}
#[test]
fn resolution_and_peer() {
    let forbidden = "::ffff:127.0.0.1".parse().unwrap();
    for list in [vec![], vec![APPROVED, forbidden]] {
        let mut p = Probe::default();
        assert_eq!(
            p.request(Some(1), false, ONLINE, ONLINE, &list, APPROVED),
            Err(NetworkDenied)
        );
        assert_eq!(p.trace, ["dns"]);
    }
    let mut p = Probe::default();
    assert_eq!(
        p.request(Some(1), true, ONLINE, ONLINE, &[APPROVED], forbidden),
        Err(EndpointChanged)
    );
    assert_eq!(p.trace, ["connect"]);
}
#[test]
fn short_body() {
    fn receive(reader: impl std::io::Read, expected: usize) -> Result<Vec<u8>, Failure> {
        use std::io::Read;
        if expected > 8 {
            return Err(Limit);
        }
        let mut buf = Vec::new();
        reader
            .take(9)
            .read_to_end(&mut buf)
            .map_err(|_| Truncated)?;
        match buf.len().cmp(&expected) {
            std::cmp::Ordering::Less => Err(Truncated),
            std::cmp::Ordering::Greater => Err(Limit),
            _ => Ok(buf),
        }
    }
    assert_eq!(receive(&b"abc"[..], 4), Err(Truncated));
    assert_eq!(receive(&b"abcd"[..], 4).unwrap(), b"abcd");
    assert_eq!(receive(&b"abcde"[..], 4), Err(Limit));
}
