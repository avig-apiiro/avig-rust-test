use ml_kem::kem::{Decapsulate, Encapsulate, Kem};
use ml_kem::MlKem1024;

/// ML-KEM-1024 (FIPS 203) key encapsulation with the ml-kem crate.
fn main() {
    let (decapsulation_key, encapsulation_key) = MlKem1024::generate_keypair();

    let (ciphertext, sender_secret) = encapsulation_key.encapsulate();
    let receiver_secret = decapsulation_key.decapsulate(&ciphertext);

    assert_eq!(sender_secret, receiver_secret);
    println!("ML-KEM-1024 shared secret length: {}", receiver_secret.len());
}
