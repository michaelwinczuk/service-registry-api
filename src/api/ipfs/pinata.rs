use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize)]
struct PinataMetadata {
    name: String,
}

#[derive(Debug, Serialize)]
struct PinataOptions {
    #[serde(rename = "cidVersion")]
    cid_version: u8,
}

#[derive(Debug, Serialize)]
struct PinJSONRequest {
    #[serde(rename = "pinataContent")]
    pinata_content: serde_json::Value,
    #[serde(rename = "pinataMetadata")]
    pinata_metadata: PinataMetadata,
    #[serde(rename = "pinataOptions")]
    pinata_options: PinataOptions,
}

#[derive(Debug, Deserialize)]
struct PinataResponse {
    #[serde(rename = "IpfsHash")]
    ipfs_hash: String,
    #[serde(rename = "PinSize")]
    pin_size: u64,
    #[serde(rename = "Timestamp")]
    timestamp: String,
}

pub struct PinataClient {
    api_key: String,
    api_secret: String,
    client: Client,
}

impl PinataClient {
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            api_key,
            api_secret,
            client: Client::new(),
        }
    }

    pub async fn pin_json(
        &self,
        content: serde_json::Value,
        name: String,
    ) -> Result<String, Box<dyn Error>> {
        let request = PinJSONRequest {
            pinata_content: content,
            pinata_metadata: PinataMetadata { name },
            pinata_options: PinataOptions { cid_version: 1 },
        };

        let response = self
            .client
            .post("https://api.pinata.cloud/pinning/pinJSONToIPFS")
            .header("pinata_api_key", &self.api_key)
            .header("pinata_secret_api_key", &self.api_secret)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("Pinata API error: {}", error_text).into());
        }

        let pinata_response: PinataResponse = response.json().await?;
        Ok(format!("ipfs://{}", pinata_response.ipfs_hash))
    }

    pub async fn pin_service_manifest(
        &self,
        manifest_path: &str,
    ) -> Result<String, Box<dyn Error>> {
        let manifest_content = std::fs::read_to_string(manifest_path)?;
        let manifest_json: serde_json::Value = serde_json::from_str(&manifest_content)?;

        self.pin_json(manifest_json, "shape-service-manifest".to_string())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pin_json() {
        let api_key = std::env::var("PINATA_API_KEY").unwrap_or_default();
        let api_secret = std::env::var("PINATA_API_SECRET").unwrap_or_default();

        if api_key.is_empty() || api_secret.is_empty() {
            println!("Skipping test: PINATA_API_KEY or PINATA_API_SECRET not set");
            return;
        }

        let client = PinataClient::new(api_key, api_secret);
        let test_json = serde_json::json!({
            "test": "data",
            "timestamp": chrono::Utc::now().to_rfc3339()
        });

        let result = client.pin_json(test_json, "test-pin".to_string()).await;
        assert!(result.is_ok());
        assert!(result.unwrap().starts_with("ipfs://"));
    }
}
