use clap::{Args, ValueEnum};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

use crate::error::RustchefError;

/// Hash algorithm selectable via the `--algo` flag.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum HashAlgo {
    #[value(name = "md5")]
    Md5,
    #[value(name = "sha1")]
    Sha1,
    #[value(name = "sha256")]
    Sha256,
    #[value(name = "sha512")]
    Sha512,
}

/// Arguments for the `hash` operation.
#[derive(Debug, Args)]
pub struct HashArgs {
    /// Hash algorithm to use
    #[arg(short, long, value_enum)]
    pub algo: HashAlgo,
}

/// Computes a digest of `input` using the algorithm selected by `args.algo`
/// and returns it as lowercase hex.
///
/// MD5 and SHA-1 are cryptographically broken — collisions are practical to
/// generate — and must never be used where security matters. They're
/// included here because they're still everywhere in CTFs, forensics, and
/// legacy-hash identification, where recomputing them against known samples
/// is exactly the point.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::hashing::{hash, HashArgs, HashAlgo};
/// let out = hash(&HashArgs { algo: HashAlgo::Sha256 }, b"hello").unwrap();
/// assert_eq!(out, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
///
/// let out = hash(&HashArgs { algo: HashAlgo::Md5 }, b"").unwrap();
/// assert_eq!(out, "d41d8cd98f00b204e9800998ecf8427e");
/// ```
pub fn hash(args: &HashArgs, input: &[u8]) -> Result<String, RustchefError> {
    let digest = match args.algo {
        HashAlgo::Md5 => {
            let mut hasher = Md5::new();
            hasher.update(input);
            hex::encode(hasher.finalize())
        }
        HashAlgo::Sha1 => {
            let mut hasher = Sha1::new();
            hasher.update(input);
            hex::encode(hasher.finalize())
        }
        HashAlgo::Sha256 => {
            let mut hasher = Sha256::new();
            hasher.update(input);
            hex::encode(hasher.finalize())
        }
        HashAlgo::Sha512 => {
            let mut hasher = Sha512::new();
            hasher.update(input);
            hex::encode(hasher.finalize())
        }
    };

    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_matches_known_vector() {
        let out = hash(&HashArgs { algo: HashAlgo::Md5 }, b"hello").unwrap();
        assert_eq!(out, "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn sha1_matches_known_vector() {
        let out = hash(&HashArgs { algo: HashAlgo::Sha1 }, b"hello").unwrap();
        assert_eq!(out, "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d");
    }

    #[test]
    fn sha256_matches_known_vector() {
        let out = hash(
            &HashArgs {
                algo: HashAlgo::Sha256,
            },
            b"hello",
        )
        .unwrap();
        assert_eq!(
            out,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn sha512_matches_known_vector() {
        let out = hash(
            &HashArgs {
                algo: HashAlgo::Sha512,
            },
            b"hello",
        )
        .unwrap();
        assert_eq!(
            out,
            "9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca\
             72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043"
        );
    }
}
