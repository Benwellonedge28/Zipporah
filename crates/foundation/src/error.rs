#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundationError {
    InvalidIdentifier,
    NilIdentifier,
    InvalidDigestEncoding,
    UnsupportedDigestAlgorithm,
    LimitExceeded,
    QuantityOverflow,
    Cancelled,
    ObserverLimit,
    AllocationFailed,
    SynchronizationFailed,
}

impl FoundationError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidIdentifier => "invalid_identifier",
            Self::NilIdentifier => "nil_identifier",
            Self::InvalidDigestEncoding => "invalid_digest_encoding",
            Self::UnsupportedDigestAlgorithm => "unsupported_digest_algorithm",
            Self::LimitExceeded => "limit_exceeded",
            Self::QuantityOverflow => "quantity_overflow",
            Self::Cancelled => "cancelled",
            Self::ObserverLimit => "observer_limit",
            Self::AllocationFailed => "allocation_failed",
            Self::SynchronizationFailed => "synchronization_failed",
        }
    }
}
impl std::fmt::Display for FoundationError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.code())
    }
}
impl std::error::Error for FoundationError {}
