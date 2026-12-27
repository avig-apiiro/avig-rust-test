use bcrypt::{hash, verify, DEFAULT_COST};

/// bcrypt password hashing with the bcrypt crate.
fn main() {
    let hashed = hash("sample password", DEFAULT_COST).unwrap();
    let verified = verify("sample password", &hashed).unwrap();
    println!("bcrypt hash {hashed} verified: {verified}");
}
