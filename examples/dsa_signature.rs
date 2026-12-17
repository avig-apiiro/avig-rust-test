use dsa::signature::{RandomizedDigestSigner, DigestVerifier};
use dsa::{Components, KeySize, SigningKey};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};

/// DSA 2048/256 digital signature over SHA-256 with the dsa crate.
fn main() {
    let mut rng = OsRng;
    let components = Components::generate(&mut rng, KeySize::DSA_2048_256);
    let signing_key = SigningKey::generate(&mut rng, components);
    let verifying_key = signing_key.verifying_key();

    let message = b"hello dsa";
    let signature = signing_key.sign_digest_with_rng(&mut rng, Sha256::new_with_prefix(message));
    let verified = verifying_key.verify_digest(Sha256::new_with_prefix(message), &signature).is_ok();
    println!("dsa signature verified: {verified}");
}
