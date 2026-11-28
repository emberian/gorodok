//! Domain-separated BLAKE3 over length-framed canonical fields.

use std::fmt;

/// 32-byte cryptographic digest with domain separation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Digest32(pub [u8; 32]);

impl Digest32 {
    pub const ZERO: Self = Self([0u8; 32]);

    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(64);
        for b in &self.0 {
            use std::fmt::Write;
            let _ = write!(&mut s, "{:02x}", b);
        }
        s
    }

    pub fn short_hex(&self) -> String {
        let mut s = String::with_capacity(12);
        for b in &self.0[..6] {
            use std::fmt::Write;
            let _ = write!(&mut s, "{:02x}", b);
        }
        s
    }
}

impl fmt::Debug for Digest32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Digest32({})", self.short_hex())
    }
}

impl fmt::Display for Digest32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short_hex())
    }
}

#[derive(Clone)]
pub struct Hasher(blake3::Hasher);

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher {
    pub fn new() -> Self {
        Self(blake3::Hasher::new())
    }

    pub fn with_domain(domain: &str) -> Self {
        Self(blake3::Hasher::new_derive_key(domain))
    }

    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    pub fn u8(&mut self, v: u8) {
        self.update(&[v]);
    }

    pub fn u16(&mut self, v: u16) {
        self.update(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.update(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.update(&v.to_le_bytes());
    }

    pub fn i32(&mut self, v: i32) {
        self.update(&v.to_le_bytes());
    }

    /// Canonical f32 encoding: canonicalizes `-0.0` to `+0.0` and all NaNs to one quiet NaN bit pattern.
    pub fn f32_canon(&mut self, v: f32) {
        let bits = if v.is_nan() {
            0x7fc0_0000u32
        } else if v == 0.0 {
            0u32
        } else {
            v.to_bits()
        };
        self.u32(bits);
    }

    pub fn field_bytes(&mut self, bytes: &[u8]) {
        self.u64(bytes.len() as u64);
        self.update(bytes);
    }

    pub fn field_str(&mut self, s: &str) {
        self.field_bytes(s.as_bytes());
    }

    pub fn digest(&mut self, d: &Digest32) {
        self.update(&d.0);
    }

    pub fn finish(self) -> Digest32 {
        Digest32(*self.0.finalize().as_bytes())
    }
}

#[cfg(test)]
pub(crate) fn digest_bytes(bytes: &[u8]) -> Digest32 {
    Digest32(*blake3::hash(bytes).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_match_blake3_derive_key() {
        let mut h = Hasher::with_domain("gorodok.test/v1");
        h.update(b"data");
        assert_eq!(h.finish().0, blake3::derive_key("gorodok.test/v1", b"data"));
        assert_ne!(Hasher::with_domain("ledger").finish(), Hasher::with_domain("seal").finish());
    }

    #[test]
    fn field_framing_prevents_concatenation_collision() {
        let mut h1 = Hasher::with_domain("gorodok.test/v1");
        h1.field_str("ab");
        h1.field_str("c");

        let mut h2 = Hasher::with_domain("gorodok.test/v1");
        h2.field_str("a");
        h2.field_str("bc");

        assert_ne!(h1.finish(), h2.finish());
    }
}
