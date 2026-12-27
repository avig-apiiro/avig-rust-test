use std::num::NonZeroU32;

use ring::pbkdf2;

/// PBKDF2-HMAC-SHA256 key derivation and verification with ring.
fn main() {
    let iterations = NonZeroU32::new(600_000).unwrap();
    let mut derived = [0u8; 32];
    pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, iterations, b"sample salt", b"sample password", &mut derived);

    let verified = pbkdf2::verify(pbkdf2::PBKDF2_HMAC_SHA256, iterations, b"sample salt", b"sample password", &derived).is_ok();
    println!("ring pbkdf2 verified: {verified}");
}
