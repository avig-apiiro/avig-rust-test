use rand::rngs::OsRng;
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey};

/// RSA encryption with a 1024-bit key and the rsa crate.
fn main() {
    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, 1024).unwrap();
    let public_key = RsaPublicKey::from(&private_key);

    let ciphertext = public_key.encrypt(&mut rng, Pkcs1v15Encrypt, b"hello rsa 1024").unwrap();
    let plaintext = private_key.decrypt(Pkcs1v15Encrypt, &ciphertext).unwrap();
    println!("rsa 1024 round trip: {}", String::from_utf8_lossy(&plaintext));
}
