use ring::rand::SystemRandom;
use ring::signature::{self, EcdsaKeyPair, KeyPair, UnparsedPublicKey};

/// ECDSA P-384 SHA-384 signature with ring.
fn main() {
    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&signature::ECDSA_P384_SHA384_FIXED_SIGNING, &rng).unwrap();
    let key_pair = EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P384_SHA384_FIXED_SIGNING, pkcs8.as_ref(), &rng).unwrap();

    let message = b"hello ring ecdsa";
    let sig = key_pair.sign(&rng, message).unwrap();
    let public_key = UnparsedPublicKey::new(&signature::ECDSA_P384_SHA384_FIXED, key_pair.public_key().as_ref());
    let verified = public_key.verify(message, sig.as_ref()).is_ok();
    println!("ring ecdsa signature verified: {verified}");
}
