use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;

use super::handlers;
use crate::api::services::db::ServiceDb;

pub fn service_routes(db: Arc<ServiceDb>) -> Router {
    Router::new()
        .route("/register", post(handlers::register_service))
        .route("/query", get(handlers::query_services))
        .with_state(db)
}
