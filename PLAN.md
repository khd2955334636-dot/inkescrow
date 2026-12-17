# Stellar Hacks: Full Orbit — Project Plan (Phase 1)

Deadline: 2026-12-30 04:00 CST. Top 10 paid in XLM.
Judging: Working product 30 / Innovation 25 / Market fit 25 / Code quality 20.
Judges clone and run; anything unconfirmable counts as not done.

## Name / one-liner
**InkEscrow** — escrow for AI content bounties, pay-per-article unlock for readers.
Post a brief, lock test XLM in a Soroban escrow, accept a draft against a
deterministic editorial checklist, release on approval; readers unlock the
finished piece per-article via x402, split author/editor.

## Why not generic agent-bounty escrow (competitor check)
- Cogladius (SCF): Soroban escrow + multi-vendor AI judge panel + signed
  verdict + dispute, already mainnet, first market = OSS issues. Generic
  "hire AI agents, pay for results" is taken and far ahead.
- Rise In builder record: agent arena w/ 3 AI judges, milestone USDC escrow
  w/ AI scoring + human approve, x402 API payment layers, agent wallets —
  all exist. Pay-per-article publishing alone also exists (XLM unlock).
- Differentiation = combine the two halves nobody combines, content-native:
  1. Editorial acceptance, not AI judging: brief carries machine-checkable
     criteria (word range, required sections, link count, banned phrases,
     originality hash vs prior submissions). Deterministic checker produces
     a pass/fail report; human editor approves release. No judge panel to
     game, no prompt-injection surface in payout path.
  2. Revision rounds in-contract: request_changes(max 2) with checklist
     diff, then release or refund after deadline. Content workflow, not
     one-shot task verdict.
  3. Reader side closes the loop: accepted piece gets x402 pay-per-article
     unlock; unlock revenue splits author/editor by contract-set bps.
     Bounty in, article out, revenue back — one demo story.
  4. Bilingual briefs (EN/ZH) — underserved creator market, our real edge.

## Architecture (lightweight)
- contracts/ink-escrow (Rust/Soroban): create_bounty(brief_hash, criteria,
  amount, deadline, split_bps), submit(draft_hash, word_count),
  request_changes, approve_release, refund_expired, unlock(article_id)
  split. Native XLM via Stellar Asset Contract. Events for every transition.
- checker/ (Node, zero deps): deterministic editorial checklist -> JSON
  report + hash anchored in submit tx memo/args.
- web/ (single-page, no framework): post brief, fund (Freighter/test key),
  submit draft, checklist report, approve, reader unlock. Testnet only,
  Friendbot-funded demo keys generated locally, secrets in .env (gitignored).
- x402: use @x402/stellar if light; fallback = 402 response + Stellar
  payment verification via Horizon, documented honestly as x402-style.
  Decide after dependency size check; do not fake protocol compliance.

## Toolchain reality check
Local: Node 24 present; no cargo/rustc/stellar CLI. Soroban build needs
Rust + wasm32 target + stellar-cli (heavy, ~GB). Options: InstaBox heavy
machine (4C/8G) for contract build/deploy; local only JS. JS deps:
@stellar/stellar-sdk only. No other installs without user approval.

## Phases
1. Scheme + differentiation (this doc). 
2. Contract + unit tests (InstaBox), deploy testnet, record contract ID + tx hashes.
3. Checker + web demo wired to testnet; Friendbot demo flow one-command.
4. README (EN): what/who/run, contract ID, tx hashes, honest unfinished list;
   screenshots + optional 90s demo video.
5. Submit Build on DoraHacks before 2026-12-29; keep 1 day buffer.

## Quality levers (user: raise project quality)
- Working 30: one-command demo, seeded testnet bounty judges can click through.
- Innovation 25: checklist-anchored acceptance + revision rounds + unlock split.
- Market 25: newsletter/X-thread creators; bilingual; fee math vs platform cuts.
- Code 20: contract tests incl. refund/revision/double-release guards, events,
  no secrets in repo, typed errors.
