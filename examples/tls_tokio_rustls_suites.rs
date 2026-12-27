use tokio_rustls::rustls::{cipher_suite, kx_group, version, ClientConfig, RootCertStore};

/// Client with cipher suites and key-exchange groups set on the rustls 0.21 builder.
fn main() {
    let config = ClientConfig::builder()
        .with_cipher_suites(&[
            cipher_suite::TLS13_AES_128_GCM_SHA256,
            cipher_suite::TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384,
        ])
        .with_kx_groups(&[&kx_group::X25519, &kx_group::SECP384R1])
        .with_protocol_versions(&[&version::TLS12, &version::TLS13])
        .unwrap()
        .with_root_certificates(RootCertStore::empty())
        .with_no_client_auth();
    println!("tokio-rustls early data: {}", config.enable_early_data);
}
