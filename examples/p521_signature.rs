use p521::ecdsa::signature::{Signer, Verifier};
use p521::ecdsa::{Signature, SigningKey, VerifyingKey};

/// ECDSA signature over P-521 with the p521 crate.
fn main() {
    let signing_key = SigningKey::from_slice(&[0x01; 66]).unwrap();
    let verifying_key = VerifyingKey::from(&signing_key);

    let message = b"hello p521";
    let signature: Signature = signing_key.sign(message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("p521 signature verified: {verified}");
}
