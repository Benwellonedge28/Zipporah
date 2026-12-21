pub struct U64Range {
    min: u64,
    max: u64,
}
impl U64Range {
    pub fn new(min: u64, max: u64) -> crate::result::Result<Self> {
        if min > max {
            Err(crate::error::FoundationError::LimitExceeded)
        } else {
            Ok(Self { min, max })
        }
    }
    pub fn check(&self, value: u64) -> crate::result::Result<()> {
        if (self.min..=self.max).contains(&value) {
            Ok(())
        } else {
            Err(crate::error::FoundationError::LimitExceeded)
        }
    }
}
