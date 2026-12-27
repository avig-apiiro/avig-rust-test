use rand::rngs::OsRng;
use rsa::pss::{BlindedSigningKey, VerifyingKey};
use rsa::signature::{Keypair, RandomizedSigner, SignatureEncoding, Verifier};
use rsa::RsaPrivateKey;
use sha2::Sha256;

/// RSA-PSS signature over SHA-256 with the rsa crate.
fn main() {
    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, 3072).unwrap();
    let signing_key = BlindedSigningKey::<Sha256>::new(private_key);
    let verifying_key: VerifyingKey<Sha256> = signing_key.verifying_key();

    let message = b"hello rsa pss";
    let signature = signing_key.sign_with_rng(&mut rng, message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("rsa pss signature ({} bytes) verified: {verified}", signature.to_bytes().len());
}
