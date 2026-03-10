use axum::Router;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::info;

mod api;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "service_registry_api=info,tower_http=info".into()),
        )
        .init();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://./data/registry.db".into());

    // Create data directory if needed
    if database_url.starts_with("sqlite://./") {
        tokio::fs::create_dir_all("./data").await?;
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&format!("{}?mode=rwc", database_url))
        .await?;

    // Run migrations
    sqlx::query(include_str!("../migrations/004_service_registry.sql"))
        .execute(&pool)
        .await
        .unwrap_or_else(|_| {
            info!("Tables already exist, skipping migration");
            sqlx::sqlite::SqliteQueryResult::default()
        });

    let db = Arc::new(api::services::db::ServiceDb::new(pool));

    let app = Router::new()
        .nest("/api/v1/services", api::services::routes::service_routes(db.clone()))
        .route("/health", axum::routing::get(|| async { "ok" }))
        .route(
            "/a2a",
            axum::routing::post(|body: axum::Json<serde_json::Value>| async move {
                axum::Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": body.get("id").cloned().unwrap_or(serde_json::json!(1)),
                    "result": {
                        "type": "service-registry-api",
                        "version": "0.1.0",
                        "capabilities": ["service-discovery", "capability-query", "registration"],
                        "status": "active"
                    }
                }))
            }),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3004".into())
        .parse()?;

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!(port, "Service Registry API listening");

    axum::serve(listener, app).await?;

    Ok(())
}
