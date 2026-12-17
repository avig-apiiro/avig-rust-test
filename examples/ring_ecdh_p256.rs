use ring::agreement;
use ring::rand::SystemRandom;

/// ECDH over NIST P-256 with the ring crate.
fn main() {
    let rng = SystemRandom::new();
    let our_private = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &rng).unwrap();
    let peer_private = agreement::EphemeralPrivateKey::generate(&agreement::ECDH_P256, &rng).unwrap();
    let peer_public = peer_private.compute_public_key().unwrap();
    let peer = agreement::UnparsedPublicKey::new(&agreement::ECDH_P256, peer_public.as_ref());

    let shared = agreement::agree_ephemeral(our_private, &peer, |material| material.to_vec()).unwrap();
    println!("ring p-256 shared secret length: {}", shared.len());
}
