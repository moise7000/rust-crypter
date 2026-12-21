use crate::error::ProtectionError;
use aes::{Aes128, Block};
use aes::cipher::{Array, BlockCipherEncrypt, KeyInit, Key};
use rand::Rng;

// *** Generation of the protected payload ***

/// Returns a freshly generated Aes128 key.
fn keygen() -> Key<Aes128> {
    let mut key: Key<Aes128> = Array::from([0u8; 16]);
    rand::rng().fill_bytes(&mut key);
    key
}

/// Returns the padded payload.
fn pad_payload(payload: &Vec<u8>, block_size: usize) -> Vec<u8> {
    let padding_size: usize = block_size - (payload.len() % block_size);
    let mut padded_payload: Vec<u8> = payload.clone();
    padded_payload.extend(vec![padding_size as u8; padding_size]);
    padded_payload
}

/// Returns the (padded) encrypted payload.
fn crypt_payload(cipher: Aes128, payload: &Vec<u8>, block_size: usize) -> Result<Vec<u8>, ProtectionError> {
    let mut encrypted_payload: Vec<u8> = Vec::new();

    // Encrypt block by block
    for block in payload.chunks(block_size) {
        let mut aes_block: Block = Block::try_from(block).map_err(|_| {
            ProtectionError::InvalidBlockSize { expected: block_size, actual: block.len() }
        })?;
        cipher.encrypt_block(&mut aes_block);
        encrypted_payload.extend(aes_block.to_vec());
    }

    Ok(encrypted_payload)
}


/// Returns a freshly generated key and the padded encrypted payload.
pub fn protect(payload: Vec<u8>) -> Result<(Key<Aes128>,Vec<u8>), ProtectionError> {

    // Generate Aes128 key and cipher
    let aes_block_size: usize = 16;
    let key: Key<Aes128> = keygen();
    let cipher: Aes128 = Aes128::new(&key);

    let padded_payload: Vec<u8> = pad_payload(&payload, aes_block_size);

    let  encrypted_payload_bytes: Vec<u8> = crypt_payload(cipher, &padded_payload, aes_block_size)?;

    Ok((key, encrypted_payload_bytes))
}