# Contract architecture

## Initial scope

The first Soroban contract is an escrow primitive. The current code is only a deployable interface shell with constructor-set administrator metadata and a version getter. It does not custody tokens or represent a payment.

## Intended lifecycle (design target)

- `CREATED`: agreement exists; no funds have moved.
- `FUNDED`: the customer has funded the exact agreed amount.
- `RELEASED`: funds have been transferred to the agreed beneficiary.
- `REFUNDED`: funds have been returned to the customer.
- `CANCELLED`: an unfunded agreement was cancelled.

The transition rules, expiry behavior, token interface, and dispute policy must be finalized before lifecycle methods are implemented.

## Trust boundaries

- The Soroban contract is authoritative for escrow state.
- The backend indexes and verifies network activity; its database is not proof of settlement.
- The frontend must not represent a submitted transaction hash as a confirmed payment.
- Wallet signing remains with the customer or merchant wallet. The application must never collect seed phrases or private keys.
