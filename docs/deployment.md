# Testnet deployment

Deployment is not configured yet. Do not deploy this contract until the test suite passes and the escrow lifecycle has been reviewed.

The current SDK is pinned to Soroban SDK 30.0.0. Use a compatible Stellar CLI 30.x or newer and the supported `wasm32v1-none` target.

Typical workflow after installing the Stellar CLI and configuring a funded Testnet identity:

```bash
stellar --version
stellar network add --global testnet --rpc-url https://soroban-testnet.stellar.org --network-passphrase "Test SDF Network ; September 2015"
stellar contract build
```

Deployment commands and contract IDs will be documented after a reviewed WASM artifact is produced. Never commit secret keys or recovery phrases.
