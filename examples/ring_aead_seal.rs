use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};

/// AEAD encryption and decryption with ring's aead module.
fn main() {
    let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &[0x44; 32]).unwrap());

    let mut in_out = b"hello ring aead".to_vec();
    key.seal_in_place_append_tag(Nonce::assume_unique_for_key([0x55; 12]), Aad::empty(), &mut in_out).unwrap();
    let plaintext = key.open_in_place(Nonce::assume_unique_for_key([0x55; 12]), Aad::empty(), &mut in_out).unwrap();
    println!("ring aead round trip: {}", String::from_utf8_lossy(plaintext));
}
