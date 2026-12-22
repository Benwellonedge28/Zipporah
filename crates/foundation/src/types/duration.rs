#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct DurationMillis(u64);
impl DurationMillis {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u64 {
        self.0
    }
    pub fn checked_add(self, other: Self) -> crate::result::Result<Self> {
        self.0
            .checked_add(other.0)
            .map(Self::new)
            .ok_or(crate::error::FoundationError::QuantityOverflow)
    }
    pub fn as_std(self) -> std::time::Duration {
        std::time::Duration::from_millis(self.0)
    }
}
