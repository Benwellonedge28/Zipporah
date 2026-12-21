pub struct Namespace(String);
pub fn parse(input: &str, budget: crate::limits::Limit) -> crate::result::Result<Namespace> {
    use crate::error::FoundationError::*;
    budget.check(u64::try_from(input.len()).map_err(|_| QuantityOverflow)?)?;
    for part in input.split('.') {
        let mut b = part.bytes();
        if !b.next().is_some_and(|x| x.is_ascii_lowercase())
            || !b.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit())
        {
            return Err(InvalidIdentifier);
        }
    }
    let mut text = String::new();
    text.try_reserve_exact(input.len())
        .map_err(|_| AllocationFailed)?;
    text.push_str(input);
    Ok(Namespace(text))
}
impl Namespace {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
