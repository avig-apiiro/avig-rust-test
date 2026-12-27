use openssl::ssl::{SslConnector, SslMethod};

/// OpenSSL client with a hybrid post-quantum group and explicit signature algorithms. Needs OpenSSL 3.5 at run time.
fn main() {
    let mut builder = SslConnector::builder(SslMethod::tls()).unwrap();
    builder.set_groups_list("X25519MLKEM768:X25519").unwrap();
    builder.set_sigalgs_list("ECDSA+SHA256:RSA-PSS+SHA256").unwrap();
    println!("openssl groups configured: {}", builder.build().configure().is_ok());
}
