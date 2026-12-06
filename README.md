# Stellar Commerce Contracts

Rust and Soroban smart contracts for Stellar Commerce Infrastructure, beginning with escrow workflows.

## Current foundation
- Cargo workspace with a Soroban escrow contract crate.
- Soroban SDK pinned to 30.0.0.
- Constructor-set administrator metadata and interface version getter.
- Initial unit test and architecture/security/deployment notes.

## Build and test
Install Rust stable and a compatible Stellar CLI (30.x or newer).

```bash
cargo test -p stellar-commerce-escrow
stellar contract build
```

## Safety status
The current contract is a foundation shell, not an escrow implementation. It does not accept, hold, release or refund tokens. Do not deploy it for real funds. Escrow lifecycle methods will be added only with explicit authorization checks and comprehensive tests.
