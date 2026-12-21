use crate::error::FoundationError;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum IdKind {
    Principal,
    Workspace,
    Repository,
    Assignment,
    Task,
    Event,
    Artifact,
    Device,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Identifier {
    kind: IdKind,
    uuid: Uuid,
}

impl Identifier {
    pub fn from_uuid(kind: IdKind, uuid: Uuid) -> Result<Self, FoundationError> {
        if uuid.is_nil() {
            Err(FoundationError::NilIdentifier)
        } else {
            Ok(Self { kind, uuid })
        }
    }
    pub fn parse(expected_kind: IdKind, input: &str) -> Result<Self, FoundationError> {
        if input.len() != 36
            || !input.bytes().enumerate().all(|(i, b)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit() && !b.is_ascii_uppercase()
                }
            })
        {
            return Err(FoundationError::InvalidIdentifier);
        }
        Self::from_uuid(
            expected_kind,
            Uuid::parse_str(input).map_err(|_| FoundationError::InvalidIdentifier)?,
        )
    }
    pub const fn kind(&self) -> IdKind {
        self.kind
    }
    pub const fn as_uuid(&self) -> &Uuid {
        &self.uuid
    }
}
