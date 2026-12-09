# Stellar Commerce Contracts

Rust and Soroban smart contracts for Stellar Commerce Infrastructure, beginning with escrow workflows.

## Escrow contract

The Soroban escrow contract now implements a minimal token-custody lifecycle:

- Create an immutable escrow agreement.
- Fund it with the exact agreed token amount.
- Release the full amount to the agreed seller with buyer authorization.
- Refund the buyer after the agreed expiry ledger.
- Cancel an agreement before funding.
- Read escrow state and emit lifecycle events.
- Restrict creation to administrator-enabled token contracts.
- Refresh persistent escrow-record and contract-instance TTL to cover escrow expiry plus a recovery grace period (30-day maximum escrow duration).

The first version intentionally has no dispute arbitration, partial release, fees, or admin override. The contract administrator configures the supported-token allowlist. See [the architecture](docs/architecture.md) and [security checklist](docs/security.md) before extending the design.

## Build and test

Install Rust stable and a compatible Stellar CLI (30.x or newer).

```bash
cargo test -p stellar-commerce-escrow
stellar contract build
```

## Safety status

This implementation is an initial testable lifecycle, not an audited production escrow. Do not deploy it for real funds. Run the full test suite and WASM build, review the authorization and asset policy, and complete independent security review and testnet validation before mainnet use.
