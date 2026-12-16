# Contract architecture

## Escrow scope

The Soroban escrow contract represents one immutable agreement per deployed instance. The constructor stores the buyer, seller, token contract, exact positive amount, and future expiry timestamp. It rejects identical buyer/seller addresses, non-positive amounts, and expiry values that are not in the future.

## Lifecycle

| State | Entry condition | Permitted transition |
| --- | --- | --- |
| `CREATED` | Constructor completed | Buyer funds exact amount → `FUNDED` |
| `FUNDED` | Buyer token transfer succeeds | Buyer approves release → `RELEASED`; or after expiry buyer approves refund → `REFUNDED` |
| `RELEASED` | Seller received exact amount | Terminal |
| `REFUNDED` | Buyer received exact amount after expiry | Terminal |

Each instance has fixed terms. There is no method to change the buyer, seller, token, amount, or expiry after construction. One-time state checks prevent repeat funding, release, and refund. Soroban invocation atomicity ensures a failed token transfer reverts the invocation rather than persisting a successful state transition.

## Trust boundaries

- The Soroban contract is authoritative for escrow state and token transfers.
- The backend may index and verify network activity; its database is not proof of settlement.
- The frontend must not represent a submitted transaction hash as a confirmed payment.
- Wallet signing remains with the customer or merchant wallet. The application must never collect seed phrases or private keys.

## Explicit non-goals in this iteration

Dispute arbitration, partial payouts, multi-party approvals, admin recovery, and upgrade governance are not implemented. The contract is experimental and has not undergone an independent security audit.
