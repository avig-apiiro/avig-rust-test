use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;

/// PBKDF2-HMAC-SHA256 key derivation with the pbkdf2 crate.
fn main() {
    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(b"sample password", b"sample salt", 600_000, &mut key);
    println!("pbkdf2 derived key: {key:02x?}");
}
