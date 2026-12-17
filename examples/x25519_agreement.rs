use x25519_dalek::{EphemeralSecret, PublicKey};

/// X25519 key agreement (RFC 7748) with the x25519-dalek crate.
fn main() {
    let our_secret = EphemeralSecret::random();
    let our_public = PublicKey::from(&our_secret);

    let their_secret = EphemeralSecret::random();
    let their_public = PublicKey::from(&their_secret);

    let shared = our_secret.diffie_hellman(&their_public);
    println!("x25519 shared secret: {:?}", shared.as_bytes());
    println!("our public key: {:?}", our_public.as_bytes());
}
