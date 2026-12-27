use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

/// Ed25519 signature with the ed25519-dalek crate.
fn main() {
    let signing_key = SigningKey::from_bytes(&[0x33; 32]);
    let verifying_key: VerifyingKey = signing_key.verifying_key();

    let message = b"hello ed25519";
    let signature: Signature = signing_key.sign(message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("ed25519-dalek signature verified: {verified}");
}
