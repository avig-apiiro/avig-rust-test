use des::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use des::cipher::generic_array::GenericArray;
use des::Des;
use rand::rngs::OsRng;
use rand::RngCore;

/// Single DES block encryption with the des crate.
fn main() {
    let mut key = [0u8; 8];
    OsRng.fill_bytes(&mut key);
    let cipher = Des::new(&GenericArray::from(key));

    let mut block = GenericArray::clone_from_slice(b"hellodes");
    cipher.encrypt_block(&mut block);
    cipher.decrypt_block(&mut block);
    println!("des round trip: {}", String::from_utf8_lossy(&block));
}
