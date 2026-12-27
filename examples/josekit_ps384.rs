use josekit::jws::{self, JwsHeader, PS384};

/// JWS PS384 (RSA-PSS with SHA-384) signature with josekit.
fn main() {
    let key_pair = PS384.generate_key_pair(3072).unwrap();
    let signer = PS384.signer_from_der(key_pair.to_der_private_key()).unwrap();
    let verifier = PS384.verifier_from_der(key_pair.to_der_public_key()).unwrap();

    let token = jws::serialize_compact(b"hello josekit ps384", &JwsHeader::new(), &signer).unwrap();
    let verified = jws::deserialize_compact(&token, &verifier).is_ok();
    println!("josekit PS384 signature verified: {verified}");
}
