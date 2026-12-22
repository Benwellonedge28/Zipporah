use crate::error::FoundationError;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DigestAlgorithm {
    Sha256,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Digest {
    algorithm: DigestAlgorithm,
    bytes: [u8; 32],
}

impl Digest {
    pub const fn from_sha256(bytes: [u8; 32]) -> Self {
        Self {
            bytes,
            algorithm: DigestAlgorithm::Sha256,
        }
    }
    pub const fn algorithm(&self) -> DigestAlgorithm {
        self.algorithm
    }
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
    pub fn parse(input: &str) -> Result<Self, FoundationError> {
        use FoundationError::*;
        let (tag, text) = input.split_once(':').ok_or(InvalidDigestEncoding)?;
        if tag.is_empty()
            || text.is_empty()
            || text.contains(':')
            || !input.bytes().all(|b| b.is_ascii_graphic())
            || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(InvalidDigestEncoding);
        }
        if tag != "sha256" {
            return Err(UnsupportedDigestAlgorithm);
        }
        if text.len() != 64
            || !text
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(InvalidDigestEncoding);
        }
        let mut bytes = [0; 32];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = u8::from_str_radix(&text[2 * i..2 * i + 2], 16)
                .map_err(|_| InvalidDigestEncoding)?
        }
        Ok(Self::from_sha256(bytes))
    }
    pub fn write_tagged(&self, out: &mut [u8; 71]) {
        let h = b"0123456789abcdef";
        out[..7].copy_from_slice(b"sha256:");
        for (chunk, b) in out[7..].as_chunks_mut::<2>().0.iter_mut().zip(self.bytes) {
            chunk[0] = h[(b >> 4) as usize];
            chunk[1] = h[(b & 15) as usize]
        }
    }
}
