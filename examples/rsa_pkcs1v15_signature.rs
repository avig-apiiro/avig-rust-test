use rand::rngs::OsRng;
use rsa::{Pkcs1v15Sign, RsaPrivateKey, RsaPublicKey};
use sha2::{Digest, Sha256};

/// RSA PKCS#1 v1.5 signature over SHA-256 with the rsa crate.
fn main() {
    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, 2048).unwrap();
    let public_key = RsaPublicKey::from(&private_key);

    let digest = Sha256::digest(b"hello rsa pkcs1v15");
    let signature = private_key.sign(Pkcs1v15Sign::new::<Sha256>(), &digest).unwrap();
    let verified = public_key.verify(Pkcs1v15Sign::new::<Sha256>(), &digest, &signature).is_ok();
    println!("rsa pkcs1v15 signature verified: {verified}");
}
