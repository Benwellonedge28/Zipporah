#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}
impl Version {
    pub fn parse(value: &str) -> crate::result::Result<Self> {
        use crate::error::FoundationError::*;
        let mut parts = value.split('.');
        let [Some(a), Some(b), Some(c), None] =
            [parts.next(), parts.next(), parts.next(), parts.next()]
        else {
            return Err(InvalidIdentifier);
        };
        if [a, b, c].iter().any(|v| {
            v.is_empty()
                || (v.len() > 1 && v.starts_with('0'))
                || !v.bytes().all(|x| x.is_ascii_digit())
        }) {
            return Err(InvalidIdentifier);
        }
        let number = |v: &str| v.parse::<u16>().map_err(|_| QuantityOverflow);
        Ok(Self {
            major: number(a)?,
            minor: number(b)?,
            patch: number(c)?,
        })
    }
}
