# GainCraft v0.4.1

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

## New in 0.4.1

- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.
- Fixed: Copy and paste work with other programs, web links open in the browser, and languages such as Japanese and Chinese show up properly.

## New in 0.4.0

- A won deal in dealcraft (`deal.won`) creates or updates the customer account and adds recurring EUR value to ARR. A repeated event changes nothing.
- Send renewals and expansions to sales: `gain_send_to_sales`, CLI `to-sales`, or Customer 360 > To sales.
- Window: eleven skins, and a tabbed Help Center with readable tables and links (craft-biz v0.3.7).
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `gaincraft-0.4.1-setup.exe`: installer for your user account, no admin rights needed.
- `gaincraft-app.exe`: the desktop window.
- `gaincraft.exe`: command line and MCP server.
- `gaincraft-v0.4.1.mcpb`: extension for Claude Desktop.
- `gaincraft-0.4.1-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.

---

Earlier releases:

# gaincraft v0.3.1

Customer health for small B2B, local, one SQLite file. Windows x64.

## Downloads

- `gaincraft-app.exe`: the desktop window.
- `gaincraft.exe`: CLI and MCP server (`gaincraft mcp --allow-path <dir>`).
- `gaincraft-0.3.1-setup.exe`: per-user installer for both (no admin rights). Customer data stays in `%LOCALAPPDATA%\gaincraft`.
- `gaincraft-v0.3.1.mcpb`: MCP bundle.

## What is new

- `gain_usage_pull` reads aggregate usage from a SQLite product database. The connection is read-only. Per-person columns are refused.
- Commands > Run Scheduled Pass (`gain_tick`) and Commands > Show Alerts (`gain_alerts`).

- Full menu bar (File, Edit, View, Insert, Modify, Commands, Window, Help) with keyboard shortcuts and the Help suite: command palette, shortcut sheet (F1), project docs, licenses, about.
- Undo / redo for edits made in the window.
- Churn audit: who is at risk now and why, and a backtest of customers who left.
- Health report export (CSV or Markdown) and database backup.
- Manual calls to action; German CTA titles; 12-month health trend in Customer 360.
- Contract amendments and terminations and positive survey signals are understood (the sending apps do not emit them yet).
- Databases from 0.2.0 are upgraded in place on first open.

Synthetic demo data only (`gaincraft demo-seed`). No per-person tracking. See HELP.md and docs/PRD.md.
