use std::fs::File;
use std::io::Read;
use std::path::Path;
use sha1::{Digest, Sha1};
use crate::error::{Error, Result};

pub fn sha1_hex(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(bytes);
    hex(&h.finalize())
}

/// Streaming hash: never loads a jar into memory.
pub fn sha1_file(path: &Path) -> Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha1::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

pub fn verify_file(path: &Path, expected_sha1: &str) -> Result<bool> {
    if !path.is_file() { return Ok(false); }
    Ok(sha1_file(path)?.eq_ignore_ascii_case(expected_sha1))
}

pub fn require_hash(path: &Path, expected_sha1: &str) -> Result<()> {
    let actual = sha1_file(path)?;
    if actual.eq_ignore_ascii_case(expected_sha1) { Ok(()) } else {
        Err(Error::HashMismatch {
            path: path.display().to_string(),
            expected: expected_sha1.to_string(),
            actual,
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes { s.push_str(&format!("{b:02x}")); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sha1_of_empty_input() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn known_sha1_of_abc() {
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    fn verify_detects_mismatch() {
        let p = std::env::temp_dir().join("vertex-hash-test.bin");
        std::fs::write(&p, b"abc").unwrap();
        assert!(verify_file(&p, "a9993e364706816aba3e25717850c26c9cd0d89d").unwrap());
        assert!(!verify_file(&p, "0000000000000000000000000000000000000000").unwrap());
        let err = require_hash(&p, "0000").unwrap_err();
        assert!(matches!(err, Error::HashMismatch { .. }));
        std::fs::remove_file(&p).ok();
    }
}
