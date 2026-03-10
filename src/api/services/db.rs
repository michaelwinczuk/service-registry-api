use sqlx::{SqlitePool, Row};
use std::error::Error;

use super::models::ServiceMetadata;

pub struct ServiceDb {
    pool: SqlitePool,
}

impl ServiceDb {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert_service(&self, service: &ServiceMetadata) -> Result<(), Box<dyn Error>> {
        let capabilities_json = serde_json::to_string(&service.capabilities)?;

        sqlx::query(
            r#"
            INSERT INTO service_registry 
            (provider_address, metadata_uri, capabilities, registered_at, active)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(provider_address) DO UPDATE SET
                metadata_uri = excluded.metadata_uri,
                capabilities = excluded.capabilities,
                active = excluded.active
            "#,
        )
        .bind(&service.provider_address)
        .bind(&service.metadata_uri)
        .bind(&capabilities_json)
        .bind(service.registered_at as i64)
        .bind(service.active)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn query_by_capability(
        &self,
        capability: &str,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<ServiceMetadata>, usize), Box<dyn Error>> {
        let total: i64 = sqlx::query(
            r#"
            SELECT COUNT(*) as count
            FROM service_registry
            WHERE active = true AND json_extract(capabilities, '$') LIKE ?
            "#,
        )
        .bind(format!("%{}%", capability))
        .fetch_one(&self.pool)
        .await?
        .get("count");

        let rows = sqlx::query(
            r#"
            SELECT provider_address, metadata_uri, capabilities, registered_at, active
            FROM service_registry
            WHERE active = true AND json_extract(capabilities, '$') LIKE ?
            ORDER BY registered_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(format!("%{}%", capability))
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let services = rows
            .into_iter()
            .map(|row| {
                let capabilities_json: String = row.get("capabilities");
                let capabilities: Vec<String> =
                    serde_json::from_str(&capabilities_json).unwrap_or_default();

                ServiceMetadata {
                    provider_address: row.get("provider_address"),
                    metadata_uri: row.get("metadata_uri"),
                    capabilities,
                    registered_at: row.get::<i64, _>("registered_at") as u64,
                    active: row.get("active"),
                }
            })
            .collect();

        Ok((services, total as usize))
    }

    pub async fn query_active_services(
        &self,
        offset: usize,
        limit: usize,
    ) -> Result<(Vec<ServiceMetadata>, usize), Box<dyn Error>> {
        let total: i64 = sqlx::query(
            r#"
            SELECT COUNT(*) as count
            FROM service_registry
            WHERE active = true
            "#,
        )
        .fetch_one(&self.pool)
        .await?
        .get("count");

        let rows = sqlx::query(
            r#"
            SELECT provider_address, metadata_uri, capabilities, registered_at, active
            FROM service_registry
            WHERE active = true
            ORDER BY registered_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let services = rows
            .into_iter()
            .map(|row| {
                let capabilities_json: String = row.get("capabilities");
                let capabilities: Vec<String> =
                    serde_json::from_str(&capabilities_json).unwrap_or_default();

                ServiceMetadata {
                    provider_address: row.get("provider_address"),
                    metadata_uri: row.get("metadata_uri"),
                    capabilities,
                    registered_at: row.get::<i64, _>("registered_at") as u64,
                    active: row.get("active"),
                }
            })
            .collect();

        Ok((services, total as usize))
    }

    pub async fn update_indexer_state(
        &self,
        key: &str,
        value: &str,
    ) -> Result<(), Box<dyn Error>> {
        sqlx::query(
            r#"
            INSERT INTO indexer_state (key, value)
            VALUES (?, ?)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value
            "#,
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_indexer_state(&self, key: &str) -> Result<Option<String>, Box<dyn Error>> {
        let row = sqlx::query(
            r#"
            SELECT value FROM indexer_state WHERE key = ?
            "#,
        )
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.get("value")))
    }
}
