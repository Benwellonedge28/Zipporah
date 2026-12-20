use crate::error::FoundationError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limit {
    ceiling: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Usage {
    limit: Limit,
    used: u64,
}

impl Limit {
    pub const fn inclusive(ceiling: u64) -> Self {
        Self { ceiling }
    }
    pub const fn ceiling(self) -> u64 {
        self.ceiling
    }
    pub fn check(self, requested: u64) -> Result<(), FoundationError> {
        if requested <= self.ceiling {
            Ok(())
        } else {
            Err(FoundationError::LimitExceeded)
        }
    }
}

impl Usage {
    pub fn new(limit: Limit, used: u64) -> Result<Self, FoundationError> {
        limit.check(used)?;
        Ok(Self { limit, used })
    }
    pub const fn remaining(self) -> u64 {
        self.limit.ceiling - self.used
    }
    pub fn charge(&mut self, amount: u64) -> Result<(), FoundationError> {
        let next = self
            .used
            .checked_add(amount)
            .ok_or(FoundationError::QuantityOverflow)?;
        self.limit.check(next)?;
        self.used = next;
        Ok(())
    }
}
