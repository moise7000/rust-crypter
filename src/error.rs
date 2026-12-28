use thiserror::Error;

/// Errors raised by the cryptographic operations.
#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("encryption failed")]
    EncryptionFailed,

    #[error("decryption failed")]
    DecryptionFailed,
}

#[derive(Debug, Error)]
pub enum ProtectionError {
    #[error("{0} file not found")]
    FileNotFound(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid block size: expected {expected} bytes, got {actual}")]
    InvalidBlockSize { expected: usize, actual: usize },

    #[error(transparent)]
    Crypto(#[from] CryptoError),

}