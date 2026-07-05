use std::collections::HashSet;
use std::sync::LazyLock;

use clap::Args;
use regex::Regex;

use crate::error::RustchefError;

static IPV4_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])\.){3}(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])\b")
        .expect("IPV4_RE is a valid regex")
});

static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b")
        .expect("EMAIL_RE is a valid regex")
});

static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://[^\s]+").expect("URL_RE is a valid regex"));

/// Extracts every valid-looking IPv4 address (0-255 per octet) from `input`,
/// one per line, deduplicated in first-seen order. Prints an empty string
/// (not an error) if none are found.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::extraction::ips;
/// let text = b"server 10.0.0.1, backup 10.0.0.1 again, bogus 999.1.1.1, dns 8.8.8.8";
/// assert_eq!(ips(text).unwrap(), "10.0.0.1\n8.8.8.8");
/// ```
pub fn ips(input: &[u8]) -> Result<String, RustchefError> {
    let text = decode_text(input, "extract-ip")?;
    Ok(dedup_ordered(
        IPV4_RE.find_iter(&text).map(|m| m.as_str().to_string()),
    ))
}

/// Extracts standard email addresses from `input`, one per line,
/// deduplicated in first-seen order. Prints an empty string (not an error)
/// if none are found.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::extraction::emails;
/// let text = b"contact a@example.com or a@example.com, also b@test.org";
/// assert_eq!(emails(text).unwrap(), "a@example.com\nb@test.org");
/// ```
pub fn emails(input: &[u8]) -> Result<String, RustchefError> {
    let text = decode_text(input, "extract-email")?;
    Ok(dedup_ordered(
        EMAIL_RE.find_iter(&text).map(|m| m.as_str().to_string()),
    ))
}

/// Extracts http/https URLs from `input`, one per line, deduplicated in
/// first-seen order. Trailing punctuation commonly used to close a sentence
/// (`.`, `,`, `)`, etc.) is trimmed off each match. Prints an empty string
/// (not an error) if none are found.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::extraction::urls;
/// let text = b"see https://example.com/a. Also https://example.com/a and http://x.co,";
/// assert_eq!(urls(text).unwrap(), "https://example.com/a\nhttp://x.co");
/// ```
pub fn urls(input: &[u8]) -> Result<String, RustchefError> {
    let text = decode_text(input, "extract-url")?;
    Ok(dedup_ordered(URL_RE.find_iter(&text).map(|m| {
        m.as_str()
            .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '"', '\''])
            .to_string()
    })))
}

/// Arguments for the `regex` operation.
#[derive(Debug, Args)]
pub struct RegexArgs {
    /// Pattern to match against the input
    pub pattern: String,
}

pub fn regex(_args: &RegexArgs, _input: &[u8]) -> Result<String, RustchefError> {
    Err(RustchefError::NotImplemented("regex"))
}

/// Keeps only the first occurrence of each item, preserving order.
fn dedup_ordered(items: impl Iterator<Item = String>) -> String {
    let mut seen = HashSet::new();
    let mut lines = Vec::new();
    for item in items {
        if seen.insert(item.clone()) {
            lines.push(item);
        }
    }
    lines.join("\n")
}

fn decode_text(input: &[u8], operation: &'static str) -> Result<String, RustchefError> {
    std::str::from_utf8(input)
        .map(str::to_string)
        .map_err(|err| RustchefError::InvalidInput {
            operation,
            message: format!("input is not valid UTF-8: {err}"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = b"Contact alice@example.com or bob@test.org.\n\
Also alice@example.com again.\n\
Visit https://example.com/page, or http://foo.bar/x?y=1.\n\
Server at 10.0.0.1 and 10.0.0.1, invalid 999.1.1.1, dns 8.8.8.8\n";

    #[test]
    fn extracts_unique_ips_in_order() {
        assert_eq!(ips(SAMPLE).unwrap(), "10.0.0.1\n8.8.8.8");
    }

    #[test]
    fn extracts_unique_emails_in_order() {
        assert_eq!(emails(SAMPLE).unwrap(), "alice@example.com\nbob@test.org");
    }

    #[test]
    fn extracts_unique_urls_in_order() {
        assert_eq!(
            urls(SAMPLE).unwrap(),
            "https://example.com/page\nhttp://foo.bar/x?y=1"
        );
    }

    #[test]
    fn no_matches_returns_empty_string_not_an_error() {
        assert_eq!(ips(b"nothing interesting here").unwrap(), "");
        assert_eq!(emails(b"nothing interesting here").unwrap(), "");
        assert_eq!(urls(b"nothing interesting here").unwrap(), "");
    }
}
