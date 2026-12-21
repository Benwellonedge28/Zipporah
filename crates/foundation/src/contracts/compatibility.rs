pub struct NegotiatedVersion {
    pub major: u16,
    pub minor: u16,
}
pub fn negotiate(
    local: crate::types::version::Version,
    peer: crate::types::version::Version,
) -> Option<NegotiatedVersion> {
    (local.major == peer.major).then_some(NegotiatedVersion {
        major: local.major,
        minor: local.minor.min(peer.minor),
    })
}
