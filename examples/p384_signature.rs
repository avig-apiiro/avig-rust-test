use p384::ecdsa::signature::{Signer, Verifier};
use p384::ecdsa::{Signature, SigningKey, VerifyingKey};

/// ECDSA signature over P-384 with the p384 crate.
fn main() {
    let signing_key = SigningKey::from_slice(&[0x22; 48]).unwrap();
    let verifying_key = VerifyingKey::from(&signing_key);

    let message = b"hello p384";
    let signature: Signature = signing_key.sign(message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("p384 signature verified: {verified}");
}
