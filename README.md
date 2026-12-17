# InkEscrow

Escrow for AI content bounties, with pay-per-article reader unlock — on Stellar (Soroban).

**One story:** an editor posts a brief and locks XLM in escrow. An author
submits a draft hash. Acceptance is not an AI judge panel: the brief carries
machine-checkable editorial criteria (word range, required sections, link
count, banned phrases), a deterministic checker produces a pass/fail report,
and a human editor approves release. Up to 2 revision rounds happen
in-contract. After release, readers unlock the piece per-article and the
revenue splits author/editor by a contract-set basis-point share. Bounty in,
article out, revenue back.

## Why

Generic "hire AI agents, pay on AI-judged results" escrow already exists.
Content workflows differ: editors need checkable criteria, revision rounds,
and a reader side that pays creators after publication. InkEscrow combines
those three, with bilingual (EN/ZH) briefs in mind — the checker counts CJK
characters as words.

## What's here

- `contracts/ink-escrow/` — Rust/Soroban contract (soroban-sdk 29):
  `create_bounty`, `submit`, `request_changes` (max 2), `approve_release`,
  `refund_expired`, `unlock` (author/editor split), `get_bounty`,
  `has_unlocked`. Native XLM via the Stellar Asset Contract. Events on every
  transition; double-release and double-unlock are rejected; only the
  claiming author may resubmit revisions.
- `checker/` — zero-dependency Node editorial checker; prints a JSON report
  with the draft SHA-256 to anchor in `submit()`.
- `web/` — single-page demo with the checker running in-browser.
- `scripts/deploy-testnet.sh` — build, test, and deploy to **testnet only**.

## Run

```bash
node checker/check.test.js
node checker/check.js draft.md checker/sample-brief.json
# contract (needs Rust + stellar-cli):
bash scripts/deploy-testnet.sh
```

## Testnet deployment

- Contract ID: `CCLDG4DNLIPY4HODNYA5WBP3JAY5V6HRF26EVYT5W3EMOLSKA5ZKQTLN`
- Explorer: https://stellar.expert/explorer/testnet/contract/CCLDG4DNLIPY4HODNYA5WBP3JAY5V6HRF26EVYT5W3EMOLSKA5ZKQTLN
- Network: Stellar testnet only. Demo keys are Friendbot-funded; no real funds.

## Honest unfinished list

- x402 reader payment is represented by the on-chain `unlock` split; a full
  x402 HTTP flow is not yet wired.
- Web demo runs the checker locally; wallet-signed contract calls from the
  page are not yet wired.
- Not audited. Testnet prototype for Stellar Hacks: Full Orbit.
