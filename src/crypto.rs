//! Authenticated encryption of binary payloads with AES-128-GCM.
//!
//! This module is responsible for:
//! - generating a random AES-128 key ([`keygen`]);
//! - encrypting a payload of any length ([`encrypt`]);
//! - decrypting it and verifying its integrity ([`decrypt`]).
//!
//! Key storage, key distribution and payload I/O are outside the scope of
//! this module.
//!
//! # Data format
//!
//! Encrypted data is laid out as follows:
//!
//! | Field      | Size                   |
//! |------------|------------------------|
//! | Nonce      | 12 bytes               |
//! | Ciphertext | same as the payload    |
//! | Tag        | 16 bytes               |
//!
use crate::error::CryptoError;
use aead::array::Array;
use aead::consts::U12;

use aes_gcm::{
    aead::{Aead, Generate, Key, KeyInit},
    Aes256Gcm, AesGcm, Nonce,
};

const NONCE_SIZE: usize = 12;

/// Returns a freshly generated AES-256 key.
///
/// The key is not stored: the caller must keep it in order to decrypt
/// the data later.
pub fn keygen() -> Key<Aes256Gcm> {
    Key::<Aes256Gcm>::generate()
}

/// Encrypts and authenticates a payload with AES-256-GCM.
///
/// A new random nonce is generated on each call.
///
/// # Arguments
///
/// * `key` - AES-128 key, typically created by [`keygen`].
/// * `payload` - Plaintext bytes, of any length. No padding is needed.
///
/// # Returns
///
/// The nonce, the ciphertext and the authentication tag, concatenated.
///
/// # Errors
///
/// Returns [`CryptoError::EncryptionFailed`] if the encryption fails,
/// for instance when the payload exceeds the AES-GCM size limit.
pub fn encrypt(key: &Key<Aes256Gcm>, payload: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let cipher = Aes256Gcm::new(&key);
    let nonce: Array<u8, U12> = Nonce::generate();

    let ciphertext = cipher
        .encrypt(&nonce, payload)
        .map_err(|_| CryptoError::EncryptionFailed)?;

    let mut output = nonce.to_vec();
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

/// Decrypts data produced by [`encrypt`] and verifies its integrity.
///
/// # Arguments
///
/// * `key` - Key that was used to encrypt the data.
/// * `data` - Nonce, ciphertext and authentication tag, concatenated.
///
/// # Returns
///
/// The original plaintext payload.
///
/// # Errors
///
/// Returns [`CryptoError::DecryptionFailed`] if the data is too short
/// or was modified, or if the key is wrong.
pub fn decrypt(key: &Key<Aes256Gcm>, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let (nonce, ciphertext) = data
        .split_at_checked(NONCE_SIZE)
        .ok_or(CryptoError::DecryptionFailed)?;
    let nonce = Nonce::try_from(nonce).map_err(|_| CryptoError::DecryptionFailed)?;

    Aes256Gcm::new(key)
        .decrypt(&nonce, ciphertext)
        .map_err(|_| CryptoError::DecryptionFailed)
}
