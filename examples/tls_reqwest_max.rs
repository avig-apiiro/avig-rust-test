use reqwest::tls::Version;

/// HTTP client limited to TLS 1.1 - 1.2.
fn main() {
    let client = reqwest::Client::builder()
        .use_native_tls()
        .tls_version_min(Version::TLS_1_1)
        .tls_version_max(Version::TLS_1_2)
        .build();
    println!("reqwest client built: {}", client.is_ok());
}
