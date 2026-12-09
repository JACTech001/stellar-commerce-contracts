# Contract architecture

## Escrow lifecycle

Each escrow is keyed by a caller-supplied unique u64 ID and stores immutable buyer, seller, token, amount and expiry terms.

- CREATED: buyer-authorized agreement exists; no funds have moved.
- FUNDED: the buyer has transferred the exact agreed token amount into the contract.
- RELEASED: the buyer authorized transfer of the held amount to the pre-agreed seller.
- REFUNDED: after the expiry ledger is reached, anyone may trigger return of the held amount to the immutable buyer.
- CANCELLED: the buyer cancelled an agreement before funding.

Only these transitions are supported:
- CREATED -> FUNDED
- CREATED -> CANCELLED
- FUNDED -> RELEASED
- FUNDED -> REFUNDED (at or after expiry)

The buyer authorizes creation, funding, release and cancellation. Expiry refunds are permissionless to trigger, but the immutable buyer remains the only beneficiary. Seller and token addresses, amount and expiry cannot be changed after creation. The contract uses the Soroban token interface and transfers funds atomically with the state transition.

The administrator manages a small supported-token allowlist in instance storage. Escrow records use persistent storage and refresh their TTL on creation, updates and reads. Contract instance/code TTL is also refreshed during contract entrypoints so administrator configuration remains available.

## Deliberate limitations

This first lifecycle iteration has no dispute arbitration, partial release, fee, multi-party approval, pause switch, or admin override. Release is buyer-authorized; refund is permissionless after expiry, with the buyer fixed as the only beneficiary. These rules are intentionally narrow and must be reviewed against the product's merchant/customer agreement before production use.

Escrow expiry is capped at 30 days. Persistent records and contract-instance TTL are extended to cover the active expiry plus a 7-day recovery grace period, subject to the network's maximum TTL. These limits must be validated on Testnet. Asset contract addresses must be verified before the administrator enables them.

## Trust boundaries

- The Soroban contract is authoritative for escrow state and token custody.
- The backend indexes and verifies network activity; its database is not proof of settlement.
- The frontend must not represent a submitted transaction hash as a confirmed payment.
- Wallet signing remains with the customer or merchant wallet. The application must never collect seed phrases or private keys.
