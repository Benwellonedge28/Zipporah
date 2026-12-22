pub trait UuidSource {
    fn next_uuid(&mut self) -> crate::result::Result<uuid::Uuid>;
}
pub fn generate(
    source: &mut dyn UuidSource,
    kind: super::identifier::IdKind,
) -> crate::result::Result<super::identifier::Identifier> {
    super::identifier::Identifier::from_uuid(kind, source.next_uuid()?)
}
