use ring::rand::SystemRandom;
use ring::signature::{self, Ed25519KeyPair, KeyPair, UnparsedPublicKey};

/// Ed25519 signature with ring.
fn main() {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    let key_pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();

    let message = b"hello ring ed25519";
    let sig = key_pair.sign(message);
    let public_key = UnparsedPublicKey::new(&signature::ED25519, key_pair.public_key().as_ref());
    let verified = public_key.verify(message, sig.as_ref()).is_ok();
    println!("ring ed25519 signature verified: {verified}");
}
