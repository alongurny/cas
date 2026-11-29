//! The hash cas-lean uses: SHA3-256. A keyed hasher puts a context string
//! (its length, then its bytes) before the data, so digests made for
//! different purposes never coincide.

use sha3::{Digest, Sha3_256};

#[derive(Clone)]
pub struct Hasher(Sha3_256);

impl Default for Hasher {
    fn default() -> Hasher {
        Hasher::new()
    }
}

impl Hasher {
    pub fn new() -> Hasher {
        Hasher(Sha3_256::new())
    }

    /// A hasher for the purpose `ctx`.
    pub fn new_derive_key(ctx: &str) -> Hasher {
        let mut h = Hasher::new();
        h.update(&(ctx.len() as u64).to_le_bytes());
        h.update(ctx.as_bytes());
        h
    }

    pub fn update(&mut self, b: &[u8]) -> &mut Hasher {
        self.0.update(b);
        self
    }

    pub fn finalize(&self) -> [u8; 32] {
        self.0.clone().finalize().into()
    }
}

/// The SHA3-256 digest of `b`.
pub fn hash(b: &[u8]) -> [u8; 32] {
    Sha3_256::digest(b).into()
}

/// Lowercase hex of `b`.
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha3_256_vector() {
        assert_eq!(super::hex(&super::hash(b"")), "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a");
    }

    #[test]
    fn contexts_separate() {
        let a = super::Hasher::new_derive_key("a").update(b"b").finalize();
        let b = super::Hasher::new_derive_key("ab").finalize();
        assert_ne!(a, b);
    }
}
