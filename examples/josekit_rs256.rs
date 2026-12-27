use josekit::jws::{self, JwsHeader, RS256};

/// JWS RS256 (RSA PKCS#1 v1.5 with SHA-256) signature with josekit.
fn main() {
    let key_pair = RS256.generate_key_pair(2048).unwrap();
    let signer = RS256.signer_from_der(key_pair.to_der_private_key()).unwrap();
    let verifier = RS256.verifier_from_der(key_pair.to_der_public_key()).unwrap();

    let token = jws::serialize_compact(b"hello josekit rs256", &JwsHeader::new(), &signer).unwrap();
    let verified = jws::deserialize_compact(&token, &verifier).is_ok();
    println!("josekit RS256 signature verified: {verified}");
}
