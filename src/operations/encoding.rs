use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use clap::Args;

use crate::error::RustchefError;

/// Arguments for the `base64` operation.
#[derive(Debug, Args)]
pub struct Base64Args {
    /// Decode instead of encode
    #[arg(short, long)]
    pub decode: bool,
}

/// Base64-encodes or -decodes `input` depending on `args.decode`.
///
/// # Examples
///
/// Encoding `hello` yields `aGVsbG8=`:
///
/// ```
/// # use rustchef::operations::encoding::{base64, Base64Args};
/// let out = base64(&Base64Args { decode: false }, b"hello").unwrap();
/// assert_eq!(out, "aGVsbG8=");
/// ```
///
/// Decoding `aGVsbG8=` yields `hello`:
///
/// ```
/// # use rustchef::operations::encoding::{base64, Base64Args};
/// let out = base64(&Base64Args { decode: true }, b"aGVsbG8=").unwrap();
/// assert_eq!(out, "hello");
/// ```
pub fn base64(args: &Base64Args, input: &[u8]) -> Result<String, RustchefError> {
    if args.decode {
        let decoded = BASE64
            .decode(input)
            .map_err(|err| RustchefError::InvalidInput {
                operation: "base64",
                message: format!("not valid base64: {err}"),
            })?;
        String::from_utf8(decoded).map_err(|err| RustchefError::InvalidInput {
            operation: "base64",
            message: format!("decoded bytes are not valid UTF-8: {err}"),
        })
    } else {
        Ok(BASE64.encode(input))
    }
}

/// Arguments for the `hex` operation.
#[derive(Debug, Args)]
pub struct HexArgs {
    /// Decode instead of encode
    #[arg(short, long)]
    pub decode: bool,
}

/// Hex-encodes or -decodes `input` depending on `args.decode`.
///
/// # Examples
///
/// Encoding `hi` yields `6869`:
///
/// ```
/// # use rustchef::operations::encoding::{hex, HexArgs};
/// let out = hex(&HexArgs { decode: false }, b"hi").unwrap();
/// assert_eq!(out, "6869");
/// ```
///
/// Decoding `6869` yields `hi`:
///
/// ```
/// # use rustchef::operations::encoding::{hex, HexArgs};
/// let out = hex(&HexArgs { decode: true }, b"6869").unwrap();
/// assert_eq!(out, "hi");
/// ```
pub fn hex(args: &HexArgs, input: &[u8]) -> Result<String, RustchefError> {
    if args.decode {
        let decoded = hex::decode(input).map_err(|err| RustchefError::InvalidInput {
            operation: "hex",
            message: format!("not valid hexadecimal: {err}"),
        })?;
        String::from_utf8(decoded).map_err(|err| RustchefError::InvalidInput {
            operation: "hex",
            message: format!("decoded bytes are not valid UTF-8: {err}"),
        })
    } else {
        Ok(hex::encode(input))
    }
}

/// Arguments for the `url` operation.
#[derive(Debug, Args)]
pub struct UrlArgs {
    /// Decode instead of encode
    #[arg(short, long)]
    pub decode: bool,
}

/// URL (percent) encodes or decodes `input` depending on `args.decode`.
///
/// # Examples
///
/// Encoding `a b` yields `a%20b`:
///
/// ```
/// # use rustchef::operations::encoding::{url, UrlArgs};
/// let out = url(&UrlArgs { decode: false }, b"a b").unwrap();
/// assert_eq!(out, "a%20b");
/// ```
///
/// Decoding `a%20b` yields `a b`:
///
/// ```
/// # use rustchef::operations::encoding::{url, UrlArgs};
/// let out = url(&UrlArgs { decode: true }, b"a%20b").unwrap();
/// assert_eq!(out, "a b");
/// ```
pub fn url(args: &UrlArgs, input: &[u8]) -> Result<String, RustchefError> {
    if args.decode {
        let text = std::str::from_utf8(input).map_err(|err| RustchefError::InvalidInput {
            operation: "url",
            message: format!("input is not valid UTF-8: {err}"),
        })?;
        urlencoding::decode(text)
            .map(|decoded| decoded.into_owned())
            .map_err(|err| RustchefError::InvalidInput {
                operation: "url",
                message: format!("not validly percent-encoded: {err}"),
            })
    } else {
        Ok(urlencoding::encode_binary(input).into_owned())
    }
}

/// Applies the ROT13 substitution cipher to `input`, rotating ASCII letters
/// by 13 places and leaving all other bytes unchanged. ROT13 is its own
/// inverse, so the same operation both encodes and decodes.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::encoding::rot13;
/// let out = rot13(b"Hello, World!").unwrap();
/// assert_eq!(out, "Uryyb, Jbeyq!");
/// assert_eq!(rot13(out.as_bytes()).unwrap(), "Hello, World!");
/// ```
pub fn rot13(input: &[u8]) -> Result<String, RustchefError> {
    let rotated: Vec<u8> = input
        .iter()
        .map(|&byte| match byte {
            b'a'..=b'z' => b'a' + (byte - b'a' + 13) % 26,
            b'A'..=b'Z' => b'A' + (byte - b'A' + 13) % 26,
            other => other,
        })
        .collect();

    String::from_utf8(rotated).map_err(|err| RustchefError::InvalidInput {
        operation: "rot13",
        message: format!("input is not valid UTF-8: {err}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encodes_known_vector() {
        let out = base64(&Base64Args { decode: false }, b"hello").unwrap();
        assert_eq!(out, "aGVsbG8=");
    }

    #[test]
    fn base64_decodes_known_vector() {
        let out = base64(&Base64Args { decode: true }, b"aGVsbG8=").unwrap();
        assert_eq!(out, "hello");
    }

    #[test]
    fn base64_decode_rejects_invalid_input() {
        let err = base64(&Base64Args { decode: true }, b"not valid base64!!").unwrap_err();
        assert!(matches!(
            err,
            RustchefError::InvalidInput {
                operation: "base64",
                ..
            }
        ));
    }

    #[test]
    fn hex_encodes_known_vector() {
        let out = hex(&HexArgs { decode: false }, b"hi").unwrap();
        assert_eq!(out, "6869");
    }

    #[test]
    fn hex_decodes_known_vector() {
        let out = hex(&HexArgs { decode: true }, b"6869").unwrap();
        assert_eq!(out, "hi");
    }

    #[test]
    fn hex_decode_rejects_odd_length_input() {
        let err = hex(&HexArgs { decode: true }, b"abc").unwrap_err();
        assert!(matches!(
            err,
            RustchefError::InvalidInput {
                operation: "hex",
                ..
            }
        ));
    }

    #[test]
    fn url_encodes_known_vector() {
        let out = url(&UrlArgs { decode: false }, b"a b").unwrap();
        assert_eq!(out, "a%20b");
    }

    #[test]
    fn url_decodes_known_vector() {
        let out = url(&UrlArgs { decode: true }, b"a%20b").unwrap();
        assert_eq!(out, "a b");
    }

    #[test]
    fn url_decode_rejects_non_utf8_result() {
        let err = url(&UrlArgs { decode: true }, b"%FF").unwrap_err();
        assert!(matches!(
            err,
            RustchefError::InvalidInput { operation: "url", .. }
        ));
    }

    #[test]
    fn rot13_is_self_inverse() {
        let encoded = rot13(b"Hello, World!").unwrap();
        assert_eq!(encoded, "Uryyb, Jbeyq!");
        assert_eq!(rot13(encoded.as_bytes()).unwrap(), "Hello, World!");
    }
}
