use ring::agreement;
use ring::rand::SystemRandom;

/// Elliptic-curve Diffie-Hellman key agreement with the ring crate.
fn main() {
    let rng = SystemRandom::new();

    let our_private = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &rng).unwrap();
    let our_public = our_private.compute_public_key().unwrap();

    let peer_private = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &rng).unwrap();
    let peer_public = peer_private.compute_public_key().unwrap();
    let peer = agreement::UnparsedPublicKey::new(&agreement::X25519, peer_public.as_ref());

    let shared = agreement::agree_ephemeral(our_private, &peer, |material| material.to_vec()).unwrap();
    println!("ring x25519 shared secret length: {}", shared.len());
    println!("our public key length: {}", our_public.as_ref().len());
}
