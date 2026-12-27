use boring::ssl::{SslConnector, SslMethod, SslVersion};

/// BoringSSL client limited to TLS 1.1 - 1.2 with explicit ciphers, curves and signature algorithms.
fn main() {
    let mut builder = SslConnector::builder(SslMethod::tls()).unwrap();
    builder.set_min_proto_version(Some(SslVersion::TLS1_1)).unwrap();
    builder.set_max_proto_version(Some(SslVersion::TLS1_2)).unwrap();
    builder.set_cipher_list("ECDHE-ECDSA-AES256-GCM-SHA384").unwrap();
    builder.set_curves_list("P-256:P-384").unwrap();
    builder.set_sigalgs_list("ECDSA+SHA256:RSA-PSS+SHA256").unwrap();
    println!("boring ciphers configured: {}", builder.build().configure().is_ok());
}
