pub fn require(condition: bool, error: crate::error::FoundationError) -> crate::result::Result<()> {
    if condition {
        Ok(())
    } else {
        Err(error)
    }
}
