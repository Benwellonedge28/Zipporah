#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct Timestamp {
    seconds: i64,
    nanosecond: u32,
}
impl Timestamp {
    pub fn from_unix_parts(seconds: i64, nanosecond: u32) -> crate::result::Result<Self> {
        if !(-62135596800..=253402300799).contains(&seconds) || nanosecond >= 1000000000 {
            return Err(crate::error::FoundationError::LimitExceeded);
        }
        Ok(Self {
            seconds,
            nanosecond,
        })
    }
    pub const fn unix_parts(self) -> (i64, u32) {
        (self.seconds, self.nanosecond)
    }
}
