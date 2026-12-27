use scrypt::{scrypt, Params};

/// scrypt key derivation with the scrypt crate.
fn main() {
    let params = Params::new(15, 8, 1, 32).unwrap();
    let mut key = [0u8; 32];
    scrypt(b"sample password", b"sample salt", &params, &mut key).unwrap();
    println!("scrypt derived key: {key:02x?}");
}
