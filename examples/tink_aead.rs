use tink_core::keyset::Handle;

/// AES-256-GCM AEAD encryption with the Tink tink-aead crate.
fn main() {
    tink_aead::init();
    let key_handle = Handle::new(&tink_aead::aes256_gcm_key_template()).unwrap();
    let aead = tink_aead::new(&key_handle).unwrap();

    let ciphertext = aead.encrypt(b"hello tink", b"sample associated data").unwrap();
    let plaintext = aead.decrypt(&ciphertext, b"sample associated data").unwrap();
    println!("tink aead round trip: {}", String::from_utf8_lossy(&plaintext));
}
