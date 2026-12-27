use josekit::jws::{self, JwsHeader, ES256};

/// JWS ES256 (ECDSA P-256 with SHA-256) signature with josekit.
fn main() {
    let key_pair = ES256.generate_key_pair().unwrap();
    let signer = ES256.signer_from_der(key_pair.to_der_private_key()).unwrap();
    let verifier = ES256.verifier_from_der(key_pair.to_der_public_key()).unwrap();

    let token = jws::serialize_compact(b"hello josekit es256", &JwsHeader::new(), &signer).unwrap();
    let verified = jws::deserialize_compact(&token, &verifier).is_ok();
    println!("josekit ES256 signature verified: {verified}");
}
