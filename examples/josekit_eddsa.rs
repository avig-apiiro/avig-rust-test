use josekit::jwk::alg::ed::EdCurve;
use josekit::jws::{self, EdDSA, JwsHeader};

/// JWS EdDSA signature over Ed25519 with josekit.
fn main() {
    let key_pair = EdDSA.generate_key_pair(EdCurve::Ed25519).unwrap();
    let signer = EdDSA.signer_from_der(key_pair.to_der_private_key()).unwrap();
    let verifier = EdDSA.verifier_from_der(key_pair.to_der_public_key()).unwrap();

    let token = jws::serialize_compact(b"hello josekit eddsa", &JwsHeader::new(), &signer).unwrap();
    let verified = jws::deserialize_compact(&token, &verifier).is_ok();
    println!("josekit EdDSA signature verified: {verified}");
}
