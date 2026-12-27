use k256::ecdsa::signature::{Signer, Verifier};
use k256::ecdsa::{Signature, SigningKey, VerifyingKey};

/// ECDSA signature over secp256k1 with the k256 crate.
fn main() {
    let signing_key = SigningKey::from_slice(&[0x22; 32]).unwrap();
    let verifying_key = VerifyingKey::from(&signing_key);

    let message = b"hello k256";
    let signature: Signature = signing_key.sign(message);
    let verified = verifying_key.verify(message, &signature).is_ok();
    println!("k256 signature verified: {verified}");
}
