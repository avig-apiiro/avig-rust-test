use openssl::ssl::{SslConnector, SslMethod, SslVersion};

/// OpenSSL client limited to TLS 1.1 - 1.2 with explicit cipher suites.
fn main() {
    let mut builder = SslConnector::builder(SslMethod::tls()).unwrap();
    builder.set_min_proto_version(Some(SslVersion::TLS1_1)).unwrap();
    builder.set_max_proto_version(Some(SslVersion::TLS1_2)).unwrap();
    builder.set_cipher_list("ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES256-GCM-SHA384").unwrap();
    builder.set_ciphersuites("TLS_AES_128_GCM_SHA256").unwrap();
    println!("openssl ciphers configured: {}", builder.build().configure().is_ok());
}
