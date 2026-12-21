# Display currency

Date: 2026-12-21

## Context

Cloud AI providers publish their API prices in US dollars, and Kalamu keeps its model catalogue, spending ledger, ceilings and spreadsheet exports in US dollars. Showing every estimate and ceiling exclusively in USD, however, can mislead researchers outside the United States into thinking they need a US-dollar account or billing arrangement, and makes budgets harder to read at a glance in euros, pounds or Canadian dollars.

At the same time, Kalamu is offline-first and privacy-preserving: it must not add a third-party exchange-rate network request at startup, nor introduce exchange-rate drift into the stored spending ledger or change the database schema.

## Decision

- Keep all stored prices, job estimates, spending ledger rows, ceilings (`default_ceiling_usd`, `month_ceiling_usd`, `ceiling_usd`), provenance records and `.xlsx`/`.csv` spending exports in **US dollars**.
- Carry an optional `exchange_rates` map (units per 1 USD, checked on `updated` from ECB reference rates) in `crates/catalog/catalog.json` (`AUD`, `CAD`, `CHF`, `EUR`, `GBP`), validated in `crates/catalog/src/checks.rs` (three-letter uppercase ISO 4217 codes, strictly positive finite numbers, `USD` equal to 1 if present) and ignored by older builds that do not know the field.
- Add `currency` (`USD`, `EUR`, `GBP`, `CAD`, `CHF`, `AUD`; default `USD`) to `Settings` in `kalamu-shell` (`crates/shell/src/settings.rs`) and expose it in `kalamu-cli settings` / `settings set currency <CODE>` as a window setting alongside `theme` and `language`.
- Add a **Currency** section (**Display currency**) at the top of **Settings › Spending**. When a non-USD currency is selected, all displayed monetary amounts (`formatUsd`) and ceiling input fields convert between USD and the chosen currency using the catalogue's approximate rate, and Spending shows the model list's date and approximate rate beside the selector while reminding the researcher that stored records and exports stay in US dollars and the provider's invoice is the reference.

## Consequences

- No new network host is contacted and the privacy policy is unchanged: rates arrive with `catalog.json` whenever the model list updates.
- No database migration is needed, and existing `settings.json` files without `currency` default cleanly to `USD`.
- Ceiling inputs entered in a non-USD currency are converted to USD cents when saved, so changing the catalogue's exchange rate later can shift the displayed ceiling slightly in that currency (the underlying USD ceiling stays fixed).
- `kalamu-cli` continues to read and print USD so scripts, `--ceiling` flags and `--json` contracts (`cost_usd`, `estimate_usd`) stay unchanged.
