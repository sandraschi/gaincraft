# GainCraft Help

## Get Started

GainCraft is a customer-health desk for small B2B businesses (5-200 customers). It combines how
much each customer uses your product, what the contract says and whether they are unhappy into a
score you can explain, and gives you a short list of calls to action. It never e-mails customers.

### First steps

1. **Start the window** (`gaincraft-app`, or `start.bat`) and press Load demo data to look
   around.
2. **Add your customers** with their mail domain, owner, seats and ARR.
3. **Import usage**: one row per customer and day (CSV, or Pull from SQLite), Dry run first.
4. **Open the Overview**: "Needs attention" lists who is at risk; Customer 360 shows why.
5. **Work the CTA cockpit**: drag a card to Done and write what was done.

## Functions

- **Accounts** with domain, owner, seats, ARR, contract dates.
- **Usage import** from CSV or read-only from a SQLite product database; aggregates only.
- **Health score** from adoption, recency and sentiment, with a capped triage modifier.
- **Calls to action** (CTAs), opened once per reason, plus your own follow-ups.
- **Signals**: what you heard in calls, and events from DeskCraft and FormCraft.
- **Renewals**: notice dates and term ends from ContractCraft.
- **Churn audit**: who is at risk now, and a backtest on customers who left.
- **Reports** (Markdown, CSV) and database backups.

## Usage (GUI, CLI & MCP)

### In the window

Overview, Accounts with Customer 360, CTA cockpit, Renewals, Signals, Import usage and
Settings. Ctrl+K shows every command with a form; F1 lists the shortcuts. The table "In the
window" below maps each task to its place.

### CLI

```powershell
gaincraft add "Kunde GmbH" --domain kunde.at --owner "Anna Mockova" --seats 12 --arr "14.400,00"
gaincraft health-all
gaincraft cta
```

Every command takes `--json` and `--db PATH`.

### MCP

`gaincraft mcp --allow-path <folder>` serves tools such as `gain_inbox_drain`,
`gain_health_all`, `gain_account_show` and `gain_triage_set` (full list in `docs/TOOLS.md`).

## Tips & Tricks

- Give every account its mail domain; DeskCraft signals are matched on it.
- A nightly full usage export is fine: importing a day again replaces it.
- Use a triage modifier with a reason when you know something the numbers do not.
- Run `gaincraft audit` after customers leave to see whether the score would have warned you.
- Ctrl+Z undoes edits made in the window since it was opened.

## Common Pitfalls & Safety

- **No per-person data.** Usage files with a user, e-mail, name, login or IP column are refused;
  keep user ids in your product database.
- **`usage-pull` opens your product database read-only** and runs one `SELECT`, with a time limit
  and a row cap.
- **One unknown account stops an import**; nothing is written until every account is known.
- **Signals, resolved CTAs, imports and applied events cannot be undone**; undo covers only edits
  in the window.
- **A triage modifier expires** and is capped at 0.8-1.2; it nudges, it does not override.
- **With fewer than five churned customers** the audit backtest is an anecdote, and it says so.
- **The MCP server only reads and writes files** in folders allowed with `--allow-path`.

## Planned Extensions

From `docs/PRD.md` (as of 2026-12-13):

- Weight tuning from the backtest once there are enough churned customers (a report only, never
  automatic).
- The senders for `contract.amended`, `contract.terminated` (ContractCraft) and `signal.positive`
  (FormCraft); GainCraft already understands these events.

## Other Crafts

- **ContractCraft** sends executed contracts (`contract.executed`), which fill in renewals.
- **DeskCraft** sends unhappy-customer signals (`signal.negative`).
- **FormCraft** sends detractors as negative signals.
- **DealCraft** sends won deals (`deal.won`); GainCraft sends renewals and expansions back to
  sales (`gain_send_to_sales`).
- `gaincraft inbox-drain` (or Signals, Apply all) applies what arrived.

## Reference

The task guide that follows was the whole of this file before 2026-12-13 and is kept as it was.

# gaincraft help

Task-oriented. Every command takes `--json` for machine output and `--db PATH` for another database. `gaincraft <verb> --help` lists all options.

## In the window

Everything below also works in `gaincraft-app`:

| Task | Where |
|---|---|
| Who is at risk | Overview: "Needs attention"; Accounts sorted worst first |
| Why a score is what it is | Accounts: select a row, Customer 360 on the right |
| Work the calls to action | CTA cockpit: drag a card onto Done, write what was done |
| Record a call, set triage, edit | Customer 360 buttons |
| Import usage | Import usage: choose the CSV, check the preview, Dry run, Import |
| Apply contracts and unhappy mails | Signals (top right): Apply all; or Commands > Drain Bus Signals |
| Who would have been flagged before they left | Commands > Audit Churn Risk; Overview > Churn audit |
| A follow-up you agreed in a call | Insert > Create Call-to-Action; Customer 360 > New CTA |
| Report for the team | File > Export Health Report (Markdown) or Export Health CSV |
| Copy of the database | File > Save Copy As |
| Take back an edit | Edit > Undo (Ctrl+Z) |
| Anything else | Ctrl+K: every command with a form |

Keys: F1 lists every shortcut (Help > Keyboard Shortcuts). The common ones: Ctrl+K commands, Ctrl+N new account, Ctrl+O import, Ctrl+E export, Ctrl+R recalculate, Ctrl+Z / Ctrl+Y undo / redo, Alt+0 Customer 360, Alt+1 to Alt+7 the views, Ctrl+mouse wheel or Ctrl +/- zoom, Ctrl+0 reset zoom, F5 reload, Esc closes a dialog; on the board arrows select, Ctrl+Left/Right move a card, Enter opens it. Theme, language, zoom, panel layout and recent databases are remembered in `ui.json` next to the database.

Undo covers edits made in the window since it was opened: account fields, retire, triage, weights, a new account, a new CTA. Signals, resolved CTAs, imports and applied bus events are records and stay as they are. File > Save folds SQLite's write-ahead log into the database file; every change is already saved when you make it.

## Add a customer

```powershell
gaincraft add "Kunde GmbH" --domain kunde.at --owner "Anna Mockova" --seats 12 --arr "14.400,00"
```

The domain matters: deskcraft signals arrive with the sender's mail domain and are matched on it. Amounts are DE format (`14.400,00`), never floats. Change later with `gaincraft update kunde.at --seats 15`; retire with `--retire`.

## Get usage numbers in

gaincraft wants one row per customer and day, nothing about individual people:

```
account;date;active_users;sessions;key_actions
kunde.at;02.11.2026;7;19;120
kunde.at;03.11.2026;8;22;131
```

`account` may be the key, the domain or the name. `sessions` and `key_actions` are optional. Typical source: `SELECT customer, day, COUNT(DISTINCT user_id) FROM events GROUP BY customer, day` in your product database, exported as CSV. The user ids stay in your database; gaincraft refuses a file that has a user, e-mail, name, login or IP column.

```powershell
gaincraft import D:\Exports\usage.csv --dry-run
gaincraft import D:\Exports\usage.csv
```

If one account in the file is unknown, nothing is written. Importing the same day again replaces it, so a nightly full export is fine.

## Pull straight from the product database

No export step, no file in between. `usage-pull` opens a SQLite product database **read-only** (`query_only`, 30 s limit, row cap) and runs one `SELECT`:

```powershell
gaincraft usage-pull --from "D:\Product\app.db" --query "SELECT customer AS account, day AS date, COUNT(DISTINCT user_id) AS active_users, COUNT(*) AS sessions FROM events GROUP BY 1, 2" --dry-run
gaincraft usage-pull --from "D:\Product\app.db" --query "..."
```

- The query must be one `SELECT` (or `WITH ... SELECT`) and must return `account`, `date`, `active_users` and optionally `sessions`, `key_actions`.
- Result columns are checked like a CSV header: `user`, `email`, `name`, `login`, `ip` and any extra column are refused. The aggregation may use `user_id` inside `COUNT(DISTINCT ...)`; only the aggregate leaves the product database.
- `date` is `YYYY-MM-DD` (or `DD.MM.YYYY`); counts must be whole numbers.
- Unknown accounts stop the whole pull before anything is written; re-running a day replaces it. `--dry-run` shows the row and account counts without writing.

## See who is at risk

```powershell
gaincraft health-all                 # worst first, ARR at risk = yellow + red
gaincraft show kunde.at              # the score and why: adoption, recency, sentiment, modifier
```

`health` and `health-all` also store a snapshot (the trend in `show`) and open CTAs. Use `--as-of 09.11.2026` to compute for another day.

## Work the calls to action

```powershell
gaincraft cta                        # open, due first
gaincraft cta-done 4 --note "Call with the owner, webshop fix scheduled"
gaincraft cta-done 5 --dismiss --note "Seasonal business, quiet in November"
```

A CTA opens once per account, kind and reference; it does not come back after you resolve it unless the reason changes (for example a new ticket).

Your own follow-ups get a CTA too:

```powershell
gaincraft cta-add kunde.at --title "Send the API roadmap" --due 20.11.2026 --note "promised in the call"
```

## Record what you heard

```powershell
gaincraft signal kunde.at --score 4 --note "Complained about invoices in the call"
gaincraft signal kunde.at --score 3 --positive --note "Renewed early, wants the API"
```

Score 1-10, older signals fade (30-day half-life) and drop out after 180 days.

## Add a judgement call (triage)

```powershell
gaincraft triage kunde.at --modifier 0.85 --reason "Our champion left in October" --days 30
gaincraft triage kunde.at --clear
```

The modifier multiplies the deterministic score and is capped at 0.8-1.2. It needs a reason of at least 10 characters and expires. This is the slot for an LLM's reading of tickets and calls: it can nudge, not override.

## Renewals

```powershell
gaincraft deadlines --days 120
```

Notice dates and term ends. Contracts executed in contractcraft fill these in automatically after `gaincraft inbox-drain`; a `renewal` CTA opens 60 days before the notice date.

## Link the other craft apps

```powershell
deskcraft signals --emit             # unhappy mails -> signal.negative
contractcraft move C-2026-003 executed   # -> contract.executed
gaincraft inbox-drain
```

Accounts that gaincraft did not know are created and flagged `auto_created`; give them seats and an owner with `update`.

gaincraft also understands these events (the senders are not built yet; until then use `update` and `signal --positive`):

| Event | From | Payload | Effect |
|---|---|---|---|
| `contract.amended` | contractcraft | `contract_id`, any of `annual_value_cents`, `term_end`, `last_notice`, `renewal_months` | only the fields sent change; unknown contract is rejected |
| `contract.terminated` | contractcraft | `contract_id`, `effective` (or `term_end`), `reason` | term end set, notice date and renewal cleared, renewal CTAs dismissed, a `termination` CTA (exit call) opens; the account stays active until you retire it |
| `signal.positive` | formcraft | `account` or `email`, `score`, `response_id`, `subject` | a positive sentiment signal |

## Churned customers and the audit

When a customer leaves, retire the account. The churn date is today unless you give one:

```powershell
gaincraft update kunde.at --retire
gaincraft update alt-kunde.at --retired-on 30.06.2026
```

Then ask how the score did:

```powershell
gaincraft audit                      # at risk now and why; backtest 90 days before each churn
gaincraft audit --lead-days 30
```

The backtest recomputes every account's score as it was `lead-days` before each churn date (from the stored usage and signals) and reports where the lost customer ranked. With fewer than five churned accounts it says the result is an anecdote; nothing is tuned automatically.

## Reports and backups

```powershell
gaincraft export D:\Reports\health.md          # Markdown for the team
gaincraft export D:\Reports\health.csv         # ; separated, DE numbers, opens in Excel
gaincraft export D:\Reports\health.csv --overwrite
gaincraft backup D:\Backup\gaincraft-2026-11-12.db
```

The report has one row per account (no per-person data). A backup never overwrites an existing file.

## Change the weights

```powershell
gaincraft weights
gaincraft weights --adoption 0.5 --recency 0.3 --sentiment 0.2
```

All three or none; they must sum to 1.

## Use it from an agent (MCP)

`gaincraft mcp --allow-path D:\Exports\usage` (add the folders for `gain_export` and `gain_backup` too). Tools are listed in [docs/TOOLS.md](docs/TOOLS.md). A good agent loop: `gain_inbox_drain`, `gain_health_all`, then for each red account `gain_account_show`, read the deskcraft tickets, and either `gain_triage_set` with a reason or leave it.
