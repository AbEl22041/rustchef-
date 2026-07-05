use crate::error::RustchefError;

/// Prints character, word, line, and byte counts for `input`, one labeled
/// metric per line.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::analysis::stats;
/// let out = stats(b"Hi there\nworld").unwrap();
/// assert_eq!(out, "Characters: 14\nWords: 3\nLines: 2\nBytes: 14");
/// ```
pub fn stats(input: &[u8]) -> Result<String, RustchefError> {
    let byte_count = input.len();
    let text = std::str::from_utf8(input).map_err(|err| RustchefError::InvalidInput {
        operation: "stats",
        message: format!("input is not valid UTF-8: {err}"),
    })?;

    let char_count = text.chars().count();
    let word_count = text.split_whitespace().count();
    let line_count = text.lines().count();

    Ok(format!(
        "Characters: {char_count}\nWords: {word_count}\nLines: {line_count}\nBytes: {byte_count}"
    ))
}

/// Computes the Shannon entropy of `input` in bits per byte, a float between
/// 0.0 (no variation, e.g. all zero bytes) and 8.0 (perfectly uniform byte
/// distribution), printed to 4 decimal places.
///
/// # Examples
///
/// ```
/// # use rustchef::operations::analysis::entropy;
/// // A single repeated byte carries no information.
/// assert_eq!(entropy(b"aaaaaaaa").unwrap(), "0.0000");
///
/// // Two equally likely symbols carry exactly 1 bit of entropy per byte.
/// assert_eq!(entropy(b"aabb").unwrap(), "1.0000");
/// ```
pub fn entropy(input: &[u8]) -> Result<String, RustchefError> {
    if input.is_empty() {
        return Ok(format!("{:.4}", 0.0));
    }

    let mut counts = [0u64; 256];
    for &byte in input {
        counts[byte as usize] += 1;
    }

    let len = input.len() as f64;
    let bits = counts
        .iter()
        .filter(|&&count| count > 0)
        .map(|&count| {
            let p = count as f64 / len;
            -p * p.log2()
        })
        .sum::<f64>()
        .abs(); // avoids printing "-0.0000" for single-symbol input (-1.0 * log2(1.0) == -0.0)

    Ok(format!("{bits:.4}"))
}

pub fn frequency(_input: &[u8]) -> Result<String, RustchefError> {
    Err(RustchefError::NotImplemented("frequency"))
}

pub fn detect(_input: &[u8]) -> Result<String, RustchefError> {
    Err(RustchefError::NotImplemented("detect"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_counts_known_vector() {
        let out = stats(b"Hi there\nworld").unwrap();
        assert_eq!(out, "Characters: 14\nWords: 3\nLines: 2\nBytes: 14");
    }

    #[test]
    fn entropy_of_uniform_bytes_is_zero() {
        assert_eq!(entropy(b"aaaaaaaa").unwrap(), "0.0000");
    }

    #[test]
    fn entropy_of_two_equal_symbols_is_one_bit() {
        assert_eq!(entropy(b"aabb").unwrap(), "1.0000");
    }

    #[test]
    fn entropy_of_empty_input_is_zero() {
        assert_eq!(entropy(b"").unwrap(), "0.0000");
    }
}
