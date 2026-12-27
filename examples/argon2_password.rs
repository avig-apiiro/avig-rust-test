use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

/// Argon2id password hashing with the argon2 crate.
fn main() {
    let salt = SaltString::from_b64("c2FtcGxlc2FsdHZhbHVl").unwrap();
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(b"sample password", &salt).unwrap().to_string();

    let parsed = PasswordHash::new(&hash).unwrap();
    let verified = argon2.verify_password(b"sample password", &parsed).is_ok();
    println!("argon2 hash {hash} verified: {verified}");
}
