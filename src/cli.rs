use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::operations::{crypto, encoding, extraction, hashing};

#[derive(Debug, Parser)]
#[command(
    name = "rustchef",
    version,
    about = "A CyberChef-inspired CLI for data transformation, encoding, hashing, extraction, and analysis"
)]
pub struct Cli {
    /// Input data. If omitted, reads from --file or stdin.
    pub input: Option<String>,

    /// Read input from a file instead of the positional argument or stdin
    #[arg(short, long, value_name = "PATH", global = true)]
    pub file: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    // --- encoding ---
    /// Base64 encode or decode
    Base64(encoding::Base64Args),
    /// Hexadecimal encode or decode
    Hex(encoding::HexArgs),
    /// URL-encode or decode
    Url(encoding::UrlArgs),
    /// ROT13 substitution cipher
    Rot13,

    // --- hashing ---
    /// Compute a hash digest (md5, sha1, sha256, sha512)
    Hash(hashing::HashArgs),

    // --- crypto ---
    /// XOR with a repeating key
    Xor(crypto::XorArgs),
    /// Caesar cipher shift
    Caesar(crypto::CaesarArgs),

    // --- extraction ---
    /// Extract IPv4 addresses found in the input
    ExtractIp,
    /// Extract email addresses found in the input
    ExtractEmail,
    /// Extract http/https URLs found in the input
    ExtractUrl,
    /// Extract matches of a custom regex pattern
    Regex(extraction::RegexArgs),

    // --- analysis ---
    /// Print character, word, line, and byte counts
    Stats,
    /// Compute the Shannon entropy of the input
    Entropy,
    /// Show byte/character frequency distribution
    Frequency,
    /// Attempt to detect the encoding/format of the input
    Detect,
}
