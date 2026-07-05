use thiserror::Error;

/// Shared error type for all rustchef operations.
#[derive(Debug, Error)]
pub enum RustchefError {
    #[error("failed to read input: {0}")]
    Io(#[from] std::io::Error),

    #[error("no input provided (pass a positional argument, --file, or pipe data via stdin)")]
    NoInput,

    #[error("operation '{0}' is not implemented yet")]
    NotImplemented(&'static str),

    #[error("invalid input for '{operation}': {message}")]
    InvalidInput {
        operation: &'static str,
        message: String,
    },
}
