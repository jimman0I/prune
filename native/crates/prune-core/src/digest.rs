//! SHA-256 and SHA-512 through Windows' own cryptography (CNG).
use windows::Win32::Security::Cryptography::{
    BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCRYPT_SHA512_ALG_HANDLE, BCryptCreateHash,
    BCryptDestroyHash, BCryptFinishHash, BCryptHashData,
};

pub struct Hasher {
    handle: BCRYPT_HASH_HANDLE,
    length: usize,
}

impl Drop for Hasher {
    fn drop(&mut self) {
        // SAFETY: made in `new`, destroyed once.
        let _ = unsafe { BCryptDestroyHash(self.handle) };
    }
}

impl Hasher {
    fn new(algorithm: BCRYPT_ALG_HANDLE, length: usize) -> Option<Hasher> {
        let mut hasher = Hasher { handle: BCRYPT_HASH_HANDLE::default(), length };
        // SAFETY: the pseudo-handle needs no closing; Windows allocates the object.
        unsafe { BCryptCreateHash(algorithm, &raw mut hasher.handle, None, None, 0) }.ok().ok()?;
        Some(hasher)
    }

    pub fn sha256() -> Option<Hasher> {
        Hasher::new(BCRYPT_SHA256_ALG_HANDLE, 32)
    }

    pub fn sha512() -> Option<Hasher> {
        Hasher::new(BCRYPT_SHA512_ALG_HANDLE, 64)
    }

    pub fn add(&mut self, bytes: &[u8]) -> Option<()> {
        // SAFETY: a live hash and a slice of what was read.
        unsafe { BCryptHashData(self.handle, bytes, 0) }.ok().ok()
    }

    pub fn finish(self) -> Option<Vec<u8>> {
        let mut out = vec![0u8; self.length];
        // SAFETY: the buffer is the algorithm's own length.
        unsafe { BCryptFinishHash(self.handle, &mut out, 0) }.ok().ok()?;
        Some(out)
    }
}

/// Everything `from` holds, hashed.
pub fn of(mut hasher: Hasher, from: &mut impl std::io::Read) -> Option<Vec<u8>> {
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        match from.read(&mut buffer).ok()? {
            0 => return hasher.finish(),
            n => hasher.add(&buffer[..n])?,
        }
    }
}

/// As `latest.yml` writes a digest.
pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let word = three.iter().fold(0u32, |w, b| w << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            let letter = LETTERS[(word >> (18 - 6 * i)) as usize & 63] as char;
            out.push(if i <= three.len() { letter } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_digests_of_abc() {
        let hex = |b: Vec<u8>| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let abc = || &b"abc"[..];
        assert_eq!(
            hex(of(Hasher::sha256().unwrap(), &mut abc()).unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            base64(&of(Hasher::sha512().unwrap(), &mut abc()).unwrap()),
            "3a81oZNherrMQXNJriBBMRLm+k6JqX6iCp7u5ktV05ohkpkqJ0/BqDa6PCOj/uu9RU1EI2Q86A4qmslPpUyknw=="
        );
    }

    #[test]
    fn base64_pads_as_the_standard_does() {
        for (plain, coded) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
    }
}
