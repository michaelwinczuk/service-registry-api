use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceMetadata {
    pub provider_address: String,
    pub metadata_uri: String,
    pub capabilities: Vec<String>,
    pub registered_at: u64,
    pub active: bool,
}

#[derive(Debug, Deserialize)]
pub struct ServiceQueryParams {
    pub capability: Option<String>,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}
