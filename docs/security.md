# Security policy and review checklist

This repository is experimental and must not be used to custody production funds.

## Implemented lifecycle controls

- Buyer-controlled transitions require explicit buyer authorization.
- Expiry refunds are permissionless to trigger, but the immutable buyer is the only refund beneficiary; no caller can redirect the funds.
- Escrow IDs are unique; duplicate creation is rejected.
- Buyer, seller, token, amount and expiry terms are immutable after creation.
- Amounts use i128 integer units; zero and negative amounts are rejected.
- Escrow creation and funding are limited to token contracts enabled by the administrator; disabling an asset blocks new funding but does not prevent release or refund of already-funded escrows.
- Persistent escrow records and the contract instance have their TTL refreshed during contract use.
- Funding transfers the exact agreed amount through the Soroban token interface.
- Release and refund are limited to FUNDED escrows and can occur only once.
- Refund is blocked until the configured expiry ledger is reached.
- Cancellation is limited to unfunded agreements.
- Token transfer and state mutation execute in the same Soroban invocation, so a failed transfer reverts the invocation.

## Required review before production

- Independently review authorization and token transfer behavior with Soroban SDK 30.0.0.
- Define the operational process for administrator-managed supported assets, including verification of token contract addresses, safe key custody and emergency disablement.
- Define dispute handling, seller protections, and the commercial meaning of buyer-authorized release.
- Validate the 30-day expiry cap, 7-day recovery grace and TTL extension behavior against the target network's protocol limits; exercise long-lived records on Testnet.
- Test malicious or incompatible token contracts and insufficient balances.
- Test expiry boundaries, competing release/refund calls, duplicate IDs, and all invalid state transitions.
- Review event schemas, contract upgrade authority, and operational recovery procedures.
- Keep authorization regression tests in CI and review them whenever privileged transitions or token-custody paths change.
- Perform independent security review/audit and testnet exercises before any mainnet deployment.

Report vulnerabilities privately to the repository maintainer rather than opening a public issue with exploit details.
