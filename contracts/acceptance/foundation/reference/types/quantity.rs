pub struct Quantity<U> {
    value: u64,
    unit: core::marker::PhantomData<U>,
}
impl<U> Quantity<U> {
    pub const fn new(value: u64) -> Self {
        Self {
            value,
            unit: core::marker::PhantomData,
        }
    }
    pub const fn get(self) -> u64 {
        self.value
    }
    pub fn checked_add(self, other: Self) -> crate::result::Result<Self> {
        self.value
            .checked_add(other.value)
            .map(Self::new)
            .ok_or(crate::error::FoundationError::QuantityOverflow)
    }
}
