
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::cipher::generic_array::GenericArray;
use aes::Aes128;
use rand::rngs::OsRng;
use rand::RngCore;

/// AES-128 block encryption with the aes crate.
fn main() {
    let mut key = [0u8; 16];
    OsRng.fill_bytes(&mut key);
    let cipher = Aes128::new(&GenericArray::from(key));

    let mut block = GenericArray::clone_from_slice(b"hello aes 128!!!");
    cipher.encrypt_block(&mut block);
    cipher.decrypt_block(&mut block);
    println!("aes 128 round trip: {}", String::from_utf8_lossy(&block));
}
