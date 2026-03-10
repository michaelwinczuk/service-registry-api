use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use super::db::ServiceDb;
use super::models::{ServiceMetadata, ServiceQueryParams};

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub metadata_uri: String,
    pub capabilities: Vec<String>,
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub success: bool,
    pub tx_hash: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct QueryResponse {
    pub services: Vec<ServiceMetadata>,
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
}

pub async fn register_service(
    State(db): State<Arc<ServiceDb>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, StatusCode> {
    // Verify signature
    // TODO: Implement signature verification

    // Store in database
    let metadata = ServiceMetadata {
        provider_address: "0x0000000000000000000000000000000000000000".to_string(), // Extract from signature
        metadata_uri: payload.metadata_uri,
        capabilities: payload.capabilities,
        registered_at: chrono::Utc::now().timestamp() as u64,
        active: true,
    };

    match db.insert_service(&metadata).await {
        Ok(_) => Ok(Json(RegisterResponse {
            success: true,
            tx_hash: Some("0x...".to_string()), // TODO: Return actual tx hash
            error: None,
        })),
        Err(e) => Ok(Json(RegisterResponse {
            success: false,
            tx_hash: None,
            error: Some(e.to_string()),
        })),
    }
}

pub async fn query_services(
    State(db): State<Arc<ServiceDb>>,
    Query(params): Query<ServiceQueryParams>,
) -> Result<Json<QueryResponse>, StatusCode> {
    let offset = params.offset.unwrap_or(0);
    let limit = params.limit.unwrap_or(10).min(100);

    let (services, total) = match params.capability {
        Some(cap) => db.query_by_capability(&cap, offset, limit).await,
        None => db.query_active_services(offset, limit).await,
    }
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(QueryResponse {
        services,
        total,
        offset,
        limit,
    }))
}
