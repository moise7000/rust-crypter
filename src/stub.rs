use aes::{Aes128, Block};
use aes::cipher::{BlockCipherDecrypt, Key};
use crate::error::ProtectionError;

fn decrypt_payload(cipher: &Aes128, block_size: usize, encrypted_payload: &Vec<u8>) -> Result<Vec<u8>, ProtectionError> {
    let mut payload: Vec<u8> = Vec::new();

    for block in encrypted_payload.chunks(block_size) {
        let mut decrypted_block: Block = Block::try_from(block).map_err(|_| {
            ProtectionError::InvalidBlockSize {
                expected: block_size,
                actual: block.len() }
            })?;
        cipher.decrypt_block(&mut decrypted_block);
        payload.extend_from_slice(&decrypted_block[..block_size]);
    }
    Ok(payload)

}

fn unpad_payload(payload: &Vec<u8>) -> Result<Vec<u8>, ProtectionError> {}

pub fn stub(cipher: Aes128, encrypted_payload: Vec<u8>) {}