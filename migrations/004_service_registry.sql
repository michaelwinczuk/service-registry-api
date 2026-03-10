-- Service Registry Tables

CREATE TABLE IF NOT EXISTS service_registry (
    provider_address TEXT PRIMARY KEY NOT NULL,
    metadata_uri TEXT NOT NULL,
    capabilities TEXT NOT NULL, -- JSON array
    registered_at INTEGER NOT NULL,
    active BOOLEAN NOT NULL DEFAULT 1
);

CREATE INDEX idx_service_registry_active ON service_registry(active);
CREATE INDEX idx_service_registry_registered_at ON service_registry(registered_at DESC);

CREATE TABLE IF NOT EXISTS indexer_state (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

-- Insert initial indexer state
INSERT OR IGNORE INTO indexer_state (key, value) VALUES ('last_indexed_block', '0');
