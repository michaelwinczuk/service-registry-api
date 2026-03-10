# ServiceRegistry + ERC-8004 Identity Bridge

Agent Infrastructure Primitive #2 — On-chain service discovery for AI agents.

## Overview

**ServiceRegistry.sol** (Shape L2): On-chain directory where infrastructure providers register services with capability descriptors, pricing, and SLAs. Charges 10 USDC registration fee.

**ShapeIdentityBridge.sol** (Ethereum Mainnet): Registers Shape L2 infrastructure in the ERC-8004 Identity Registry (0x8004A169FB4a3325136EB29fA0ceB6D2e539a432) for cross-ecosystem agent discovery.

## Features

- **Capability-based indexing**: O(1) removal, efficient queries
- **Pagination support**: Query large service lists efficiently
- **Fee management**: 10 USDC registration fee with owner withdrawal
- **Pausability**: Emergency stop mechanism
- **ERC-8004 integration**: Cross-chain agent discovery
- **IPFS metadata**: Service manifests pinned via Pinata
- **Backend API**: Rust/Axum endpoints for service discovery

## Deployment

### 1. Install Dependencies

```bash
forge install OpenZeppelin/openzeppelin-contracts@v5.0.0
forge install foundry-rs/forge-std
```

### 2. Configure Environment

```bash
cp .env.example .env
# Edit .env with your keys and addresses
```

### 3. Deploy ServiceRegistry (Shape L2)

```bash
forge script script/DeployServiceRegistry.s.sol:DeployServiceRegistry \
  --rpc-url shape \
  --broadcast \
  --verify
```

### 4. Pin Service Manifest to IPFS

```bash
cargo run --bin pin-manifest -- metadata/service_manifest.json
# Returns: ipfs://QmYourHash
```

### 5. Deploy ShapeIdentityBridge (Ethereum Mainnet)

```bash
# Update .env with METADATA_URI and SERVICE_REGISTRY_ADDRESS
forge script script/DeployShapeIdentityBridge.s.sol:DeployShapeIdentityBridge \
  --rpc-url mainnet \
  --broadcast \
  --verify
```

### 6. Register with Shape Gasback

Visit https://shape.network/gasback and register your ServiceRegistry contract.

## Testing

```bash
forge test -vvv
```

### Test Coverage

- **ServiceRegistry.t.sol**: 15 test cases
  - Registration, updates, deactivation
  - Capability indexing and queries
  - Pagination
  - Fee collection and withdrawal
  - Access control and pausability

- **ShapeIdentityBridge.t.sol**: 10 test cases
  - ERC-8004 registration
  - Shape contract mapping
  - Metadata updates
  - Access control

## API Endpoints

### POST /api/v1/services/register
Register a new service (called by event indexer).

### GET /api/v1/services/query?capability=storage&offset=0&limit=10
Query services by capability with pagination.

### GET /api/v1/services/:address
Get service details by provider address.

### GET /api/v1/services/manifest
Retrieve the ERC-8004 service manifest JSON.

## Database Schema

See `migrations/004_service_registry.sql` for SQLite schema.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Ethereum Mainnet                        │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ShapeIdentityBridge.sol                               │  │
│  │ - Stores Shape contract addresses                     │  │
│  │ - Registers in ERC-8004 Identity Registry             │  │
│  │ - Returns agentId for cross-chain discovery           │  │
│  └───────────────────────────────────────────────────────┘  │
│                            │                                 │
│                            │ registerInERC8004()             │
│                            ▼                                 │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ERC-8004 Identity Registry                            │  │
│  │ 0x8004A169FB4a3325136EB29fA0ceB6D2e539a432            │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                        Shape L2                             │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ServiceRegistry.sol                                   │  │
│  │ - Service registration (10 USDC fee)                  │  │
│  │ - Capability-based indexing                           │  │
│  │ - Pagination queries                                  │  │
│  │ - Fee withdrawal                                      │  │
│  └───────────────────────────────────────────────────────┘  │
│                            │                                 │
│                            │ Events                          │
│                            ▼                                 │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ATR Backend (Rust/Axum)                               │  │
│  │ - Event indexing                                      │  │
│  │ - SQLite caching                                      │  │
│  │ - REST API endpoints                                  │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                          IPFS                               │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ Service Manifest (ERC-8004 schema)                    │  │
│  │ - Capabilities, endpoints, contracts                  │  │
│  │ - Pinned via Pinata API                               │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## License

MIT
