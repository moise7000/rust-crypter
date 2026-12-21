use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtectionError {
    #[error("{0} file not found")]
    FileNotFound(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid block size: expected {expected} bytes, got {actual}")]
    InvalidBlockSize { expected: usize, actual: usize },

}