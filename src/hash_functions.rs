use ring::digest;
use sha2::{Sha256, Digest};
use blake2::Blake2b;
use sha3::Sha3_256;

/// Computes the SHA-256 hash of the input string.
pub fn sha256(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

/// Computes the Blake2b hash of the input string.
pub fn blake2b(input: &str) -> String {
    let mut hasher = Blake2b::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

/// Computes the SHA-3 (256-bit) hash of the input string.
pub fn sha3(input: &str) -> String {
    let mut hasher = Sha3_256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256() {
        let input = "hello world";
        let expected = "b94d27b9934d3e08a52e52d7da7dabfad3bff3b1c8052296238c60354f6b9491";
        assert_eq!(sha256(input), expected);
    }

    #[test]
    fn test_blake2b() {
        let input = "hello world";
        let expected = "256c8e72b5e3e7aa9595afde0e5cd3ddf7c176bb1da413f3d7d22c49c2e551b0ad06b7555a22dd6c091cbfdd57f2911a84b10818d2aeb8b456c803d68aa2d8d3";
        assert_eq!(blake2b(input), expected);
    }

    #[test]
    fn test_sha3() {
        let input = "hello world";
        let expected = "644bcc7e564373040c27a6cce4392f012f3c2c5f7b6d3e748d4e4210469c8884";
        assert_eq!(sha3(input), expected);
    }
}