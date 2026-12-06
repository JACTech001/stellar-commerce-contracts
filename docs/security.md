# Security policy and review checklist

This repository is experimental and must not be used to custody production funds.

Before escrow methods are merged, reviewers must verify:

- Every privileged action requires explicit authorization.
- Customer, merchant, beneficiary and token addresses are validated.
- Exact amounts and checked arithmetic are used.
- Duplicate funding, release and refund attempts are rejected.
- Token transfer failures cannot leave inconsistent escrow state.
- Agreement terms cannot be silently changed after funding.
- Asset disablement cannot strand already-funded escrows.
- Expiry boundaries and competing release/refund calls are covered by tests.
- Storage TTL, event semantics and upgrade authority are documented.

Report vulnerabilities privately to the repository maintainer rather than opening a public issue with exploit details.
