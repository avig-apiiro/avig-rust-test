use ecdsa::signature::{Signer, Verifier};
use ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::NistP256;

/// ECDSA signature with the curve-generic ecdsa crate.
fn main() {
    let signing_key = SigningKey::<NistP256>::from_slice(&[0x11; 32]).unwrap();
    let verifying_key = VerifyingKey::from(&signing_key);

    let message = b"hello ecdsa";
    let signature: Signature<NistP256> = signing_key.sign(message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("ecdsa signature verified: {verified}");
}
