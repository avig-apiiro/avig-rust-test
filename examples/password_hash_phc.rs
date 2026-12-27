use password_hash::PasswordHash;

/// Parsing a PHC password hash string with the password-hash crate.
fn main() {
    let phc = "$argon2id$v=19$m=19456,t=2,p=1$c2FtcGxlc2FsdHZhbHVl$3PAW5SJpTyW3HMKMiSozhkBjqTnHpXIBRhvVOWWlHV0";
    let parsed = PasswordHash::new(phc).unwrap();
    println!("password hash algorithm: {}, salt: {:?}", parsed.algorithm, parsed.salt);
}
