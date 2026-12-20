pub struct Provenance {
    pub source: crate::identity::identifier::Identifier,
    pub revision_digest: crate::types::digest::Digest,
    pub observed_at: crate::types::timestamp::Timestamp,
}
