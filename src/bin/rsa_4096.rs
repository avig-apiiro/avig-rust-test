use rand::rngs::OsRng;
use rsa::{BigUint, Oaep, RsaPrivateKey, RsaPublicKey};
use sha2::Sha256;

/// RSA-OAEP encryption with a 4096-bit key and an explicit public exponent.
fn main() {
    let mut rng = OsRng;
    let exponent = BigUint::from(65537u32);
    let private_key = RsaPrivateKey::new_with_exp(&mut rng, 4096, &exponent).unwrap();
    let public_key = RsaPublicKey::from(&private_key);

    let ciphertext = public_key.encrypt(&mut rng, Oaep::new::<Sha256>(), b"hello rsa 4096").unwrap();
    let plaintext = private_key.decrypt(Oaep::new::<Sha256>(), &ciphertext).unwrap();
    println!("rsa 4096 round trip: {}", String::from_utf8_lossy(&plaintext));
}
