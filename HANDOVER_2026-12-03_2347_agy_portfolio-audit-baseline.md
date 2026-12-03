---
created: 2026-12-03T23:47:00+01:00
agent: agy
model: gemini-4
status: done
tags: [gaincraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 116f709
pinned_dirty: 0
---

## What's happening right now
GainCraft is at v0.3.1 (published on GitHub Releases 2026-11-13) with a 4-crate pure-Rust workspace (`gaincraft-store`, `gaincraft-core`, `gaincraft-mcp`, `gaincraft-app`), 23 MCP tools, aggregate-only account health scoring (0-100 with explainable adoption/recency/sentiment components + 0.8-1.2 advisory modifier), CTA cockpit board, renewals timeline, churn audit + backtest, SQLite read-only `usage-pull`, Craft menu bar + Help suite, and Windows packaging (NSIS setup, portable zip, plain binaries, `.mcpb`, SHA256SUMS). README.md and docs/PRD.md are synced to v0.3.1.

## Last concrete action
- Audited `Cargo.toml` (v0.3.1), `docs/TOOLS.md` (23 tools), `README.md`, `docs/PRD.md`, and GitHub release `v0.3.1`.
- Updated `README.md` and `docs/PRD.md` in commit `116f709` (synced v0.3.0 -> v0.3.1, fixed stale 21-tool count to 23, documented published `v0.3.1` release assets).

## Next step
Wire `contract.amended` / `contract.terminated` emitters in `contractcraft` and `signal.positive` emitter in `formcraft` (GainCraft already consumes and tests all three).

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Gainsight / Planhat / ChurnZero / Totango / customer-health spreadsheets for small B2B businesses (5-200 accounts).
- **Deliberate boundaries (not missing features):** Zero per-person tracking by design (ArbVG section 96a / DSGVO — refuses CSV and SQLite query columns with user, email, name, login, or IP); no outbound messaging/campaigns; no opaque ML churn prediction (transparent weighted formula + bounded 0.8-1.2 advisory modifier); no CRM pipeline or invoicing.
- **Known honest gaps:** Session-only undo journal (not persisted across restarts); `usage-pull` supports SQLite only (no Postgres/MySQL driver); default weights/half-lives are reasoned defaults not fitted to real churn history; upstream senders for `contract.amended`, `contract.terminated`, and `signal.positive` not wired yet.
- **Cross-app bus:** Consumes `contract.executed`, `contract.amended`, `contract.terminated` from `contractcraft` and `signal.negative` / `signal.positive` from `deskcraft` and `formcraft`.
