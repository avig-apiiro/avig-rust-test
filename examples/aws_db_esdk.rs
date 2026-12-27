use std::collections::HashMap;

use aws_db_esdk::item_encryptor::client as item_encryptor_client;
use aws_db_esdk::item_encryptor::types::dynamo_db_item_encryptor_config::DynamoDbItemEncryptorConfig;
use aws_db_esdk::material_providers::client as material_providers_client;
use aws_db_esdk::material_providers::types::material_providers_config::MaterialProvidersConfig;
use aws_db_esdk::material_providers::types::AesWrappingAlg;
use aws_db_esdk::CryptoAction;
use aws_sdk_dynamodb::types::AttributeValue;

/// DynamoDB item encryption with the AWS Database Encryption SDK and a raw AES keyring.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let material_providers = material_providers_client::Client::from_conf(MaterialProvidersConfig::builder().build()?)?;
    let keyring = material_providers
        .create_raw_aes_keyring()
        .key_name("sample-key-name")
        .key_namespace("sample-key-namespace")
        .wrapping_key(vec![0x66u8; 32])
        .wrapping_alg(AesWrappingAlg::AlgAes256GcmIv12Tag16)
        .send()
        .await?;

    let config = DynamoDbItemEncryptorConfig::builder()
        .logical_table_name("sample_table")
        .partition_key_name("partition_key")
        .attribute_actions_on_encrypt(HashMap::from([
            ("partition_key".to_string(), CryptoAction::SignOnly),
            ("secret".to_string(), CryptoAction::EncryptAndSign),
        ]))
        .keyring(keyring)
        .build()?;
    let item_encryptor = item_encryptor_client::Client::from_conf(config)?;

    let item = HashMap::from([
        ("partition_key".to_string(), AttributeValue::S("sample".to_string())),
        ("secret".to_string(), AttributeValue::S("hello aws database encryption".to_string())),
    ]);
    let encrypted = item_encryptor.encrypt_item().plaintext_item(item.clone()).send().await?.encrypted_item.unwrap();
    let decrypted = item_encryptor.decrypt_item().encrypted_item(encrypted).send().await?.plaintext_item.unwrap();
    println!("aws db esdk round trip matches: {}", decrypted == item);
    Ok(())
}
