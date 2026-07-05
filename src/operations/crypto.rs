use clap::Args;

use crate::error::RustchefError;

/// Arguments for the `xor` operation.
#[derive(Debug, Args)]
pub struct XorArgs {
    /// XOR key, cycled across the input
    #[arg(short, long)]
    pub key: String,

    /// Decode: treat input as hex, XOR it, and print the recovered text
    #[arg(short, long)]
    pub decode: bool,
}

/// XORs `input` against `args.key`, cycling the key over the input's length.
///
/// Encoding (the default) takes raw bytes and outputs lowercase hex.
/// Decoding (`args.decode`) takes a hex string, XORs the decoded bytes, and
/// outputs the recovered text.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::crypto::{xor, XorArgs};
/// let encoded = xor(&XorArgs { key: "key".into(), decode: false }, b"hello").unwrap();
/// assert_eq!(encoded, "030015070a");
///
/// let decoded = xor(&XorArgs { key: "key".into(), decode: true }, encoded.as_bytes()).unwrap();
/// assert_eq!(decoded, "hello");
/// ```
pub fn xor(args: &XorArgs, input: &[u8]) -> Result<String, RustchefError> {
    if args.key.is_empty() {
        return Err(RustchefError::InvalidInput {
            operation: "xor",
            message: "key must not be empty".to_string(),
        });
    }
    let key = args.key.as_bytes();

    if args.decode {
        let decoded = hex::decode(input).map_err(|err| RustchefError::InvalidInput {
            operation: "xor",
            message: format!("not valid hexadecimal: {err}"),
        })?;
        let plaintext = xor_cycle(&decoded, key);
        String::from_utf8(plaintext).map_err(|err| RustchefError::InvalidInput {
            operation: "xor",
            message: format!("decoded bytes are not valid UTF-8: {err}"),
        })
    } else {
        Ok(hex::encode(xor_cycle(input, key)))
    }
}

fn xor_cycle(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .zip(key.iter().cycle())
        .map(|(byte, key_byte)| byte ^ key_byte)
        .collect()
}

/// Arguments for the `caesar` operation.
#[derive(Debug, Args)]
pub struct CaesarArgs {
    /// Shift amount
    #[arg(short, long)]
    pub shift: u8,
}

pub fn caesar(_args: &CaesarArgs, _input: &[u8]) -> Result<String, RustchefError> {
    Err(RustchefError::NotImplemented("caesar"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_encodes_known_vector() {
        let out = xor(
            &XorArgs {
                key: "key".into(),
                decode: false,
            },
            b"hello",
        )
        .unwrap();
        assert_eq!(out, "030015070a");
    }

    #[test]
    fn xor_round_trips() {
        let args_encode = XorArgs {
            key: "key".into(),
            decode: false,
        };
        let encoded = xor(&args_encode, b"hello world").unwrap();

        let args_decode = XorArgs {
            key: "key".into(),
            decode: true,
        };
        let decoded = xor(&args_decode, encoded.as_bytes()).unwrap();
        assert_eq!(decoded, "hello world");
    }

    #[test]
    fn xor_rejects_empty_key() {
        let err = xor(
            &XorArgs {
                key: String::new(),
                decode: false,
            },
            b"hello",
        )
        .unwrap_err();
        assert!(matches!(
            err,
            RustchefError::InvalidInput { operation: "xor", .. }
        ));
    }

    #[test]
    fn xor_decode_rejects_invalid_hex() {
        let err = xor(
            &XorArgs {
                key: "key".into(),
                decode: true,
            },
            b"zz",
        )
        .unwrap_err();
        assert!(matches!(
            err,
            RustchefError::InvalidInput { operation: "xor", .. }
        ));
    }
}
