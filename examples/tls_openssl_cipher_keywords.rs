use openssl::ssl::{SslConnector, SslMethod};

/// OpenSSL client with a keyword cipher string that cannot be expanded to suites.
fn main() {
    let mut builder = SslConnector::builder(SslMethod::tls()).unwrap();
    builder.set_cipher_list("HIGH:!aNULL:!MD5").unwrap();
    println!("openssl keyword ciphers configured: {}", builder.build().configure().is_ok());
}
