# Stellar Commerce Contracts

Rust and Soroban smart contracts for Stellar Commerce Infrastructure, beginning with a single-agreement token escrow primitive.

## Escrow lifecycle

Each deployed `EscrowContract` instance represents one agreement. Its constructor fixes the buyer, seller, token contract, exact amount, and Unix ledger-timestamp expiry.

- `Created`: terms are initialized and no funds have moved.
- `Funded`: the buyer has authorized transfer of the exact agreed amount into the escrow contract.
- `Released`: the buyer has authorized transfer of the escrowed amount to the fixed seller.
- `Refunded`: after expiry, the buyer has authorized return of the escrowed amount.

The contract rejects invalid terms, funding outside the Created state, release/refund outside the Funded state, and refunds before expiry. State changes and token transfers execute in the same Soroban invocation, so a failed transfer does not leave a successful state transition.

## Build and test

The workspace targets Rust 1.91+ and Soroban SDK 30.0.0.

```bash
rustup target add wasm32v1-none
cargo fmt --all -- --check
cargo test -p stellar-commerce-escrow
cargo clippy --workspace --all-targets -- -D warnings
stellar contract build
```

## Security and scope

This is an experimental primitive, not audited production custody software. It does not implement dispute arbitration, partial release, multi-party approvals, or administrator intervention. Release requires buyer approval; after expiry, refund requires buyer approval. Deploy one contract instance per agreement and review the security notes before any Testnet or production deployment. Never commit secret keys or recovery phrases.
