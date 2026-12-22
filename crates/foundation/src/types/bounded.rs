pub struct BoundedBytes(Vec<u8>);
impl BoundedBytes {
    pub fn try_copy(input: &[u8], limit: crate::limits::Limit) -> crate::result::Result<Self> {
        limit.check(
            u64::try_from(input.len())
                .map_err(|_| crate::error::FoundationError::QuantityOverflow)?,
        )?;
        let mut v = Vec::new();
        v.try_reserve_exact(input.len())
            .map_err(|_| crate::error::FoundationError::AllocationFailed)?;
        v.extend_from_slice(input);
        Ok(Self(v))
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.0
    }
}
