# Security policy and review checklist

This repository is experimental and must not be used to custody production funds. The escrow primitive has not undergone an independent security audit.

## Implemented controls

- Constructor fixes buyer, seller, token contract, amount, and expiry for the lifetime of an instance.
- Constructor rejects identical buyer/seller addresses, non-positive amounts, and non-future expiry.
- Buyer authorization is required for funding, release, and refund.
- Funding transfers the exact agreed amount; there are no caller-supplied amount or recipient parameters.
- Release always pays the fixed seller.
- Refund is blocked until the expiry timestamp and always returns funds to the fixed buyer.
- State checks reject repeat funding, release, or refund.
- Token transfers and state updates occur in one Soroban invocation.

## Remaining review requirements

- Review token-contract trust assumptions and supported asset policies before deployment.
- Add explicit authorization-negative tests using non-mocked authorization contexts.
- Validate storage TTL strategy for long-lived agreements.
- Review event semantics, deployment/upgrade governance, and operational recovery.
- Add integration tests against the intended Testnet token and wallet flows.
- Obtain independent Soroban security review before any production custody use.

Report vulnerabilities privately to the repository maintainer rather than opening a public issue with exploit details.
