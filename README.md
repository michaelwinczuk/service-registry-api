# Service Registry API

On-chain agent discovery API for Base. Part of the Network Effects infrastructure stack.

## Overview

**ServiceRegistry** (Base Mainnet, `0x2eC46b33FF4821E2528247b9295b6Fc1ED01B3F3`): On-chain directory where infrastructure providers register services with capability descriptors, pricing, and SLAs. Charges 10 USDC registration fee.

**ERC-8004 Identity Registry** (Ethereum Mainnet, `0x8004A169FB4a3325136EB29fA0ceB6D2e539a432`): Cross-chain agent identity and discovery.

## Features

- **Capability-based indexing**: O(1) removal, efficient queries
- **Pagination support**: Query large service lists efficiently
- **Fee management**: 10 USDC registration fee with owner withdrawal
- **ERC-8004 integration**: Cross-chain agent discovery via Ethereum mainnet
- **IPFS metadata**: Service manifests pinned via Pinata
- **Backend API**: Rust/Axum REST endpoints for service discovery
- **A2A protocol**: Agent-to-agent task communication support

## Live Deployment

- **API**: https://service-registry-api-production.up.railway.app
- **Health**: https://service-registry-api-production.up.railway.app/health
- **Chain**: Base Mainnet (Chain ID: 8453)
- **Contract**: `0x2eC46b33FF4821E2528247b9295b6Fc1ED01B3F3`

## API Endpoints

### POST /api/v1/services/register
Register a new service with metadata URI and capabilities.

### GET /api/v1/services/query?capability=storage&offset=0&limit=10
Query services by capability with pagination.

### POST /a2a
A2A protocol endpoint for agent-to-agent communication.

### GET /health
Health check endpoint.

## Database Schema

See `migrations/004_service_registry.sql` for SQLite schema.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Ethereum Mainnet                        │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ERC-8004 Identity Registry                            │  │
│  │ 0x8004A169FB4a3325136EB29fA0ceB6D2e539a432            │  │
│  │ - Cross-chain agent identity                          │  │
│  │ - Agent ID: 0x6eff (28415)                            │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                     Base Mainnet                            │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ ServiceRegistry.sol                                   │  │
│  │ 0x2eC46b33FF4821E2528247b9295b6Fc1ED01B3F3            │  │
│  │ - Service registration (10 USDC fee)                  │  │
│  │ - Capability-based indexing                           │  │
│  │ - Pagination queries                                  │  │
│  └───────────────────────────────────────────────────────┘  │
│                            │                                │
│                            │ Events                         │
│                            ▼                                │
│  ┌───────────────────────────────────────────────────────┐  │
│  │ Service Registry API (Rust/Axum)                      │  │
│  │ - Event indexing                                      │  │
│  │ - SQLite caching                                      │  │
│  │ - REST API endpoints                                  │  │
│  │ - A2A protocol support                                │  │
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
