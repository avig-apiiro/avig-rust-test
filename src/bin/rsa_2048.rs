use rand::rngs::OsRng;
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey};
use sha2::Sha256;

/// RSA-OAEP encryption with a 2048-bit key and the rsa crate.
fn main() {
    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, 2048).unwrap();
    let public_key = RsaPublicKey::from(&private_key);

    let ciphertext = public_key.encrypt(&mut rng, Oaep::new::<Sha256>(), b"hello rsa 2048").unwrap();
    let plaintext = private_key.decrypt(Oaep::new::<Sha256>(), &ciphertext).unwrap();
    println!("rsa 2048 round trip: {}", String::from_utf8_lossy(&plaintext));
}
