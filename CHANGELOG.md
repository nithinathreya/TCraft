# Changelog

All notable changes to **TCraft** are documented in this file.

## [0.0.2-alpha] - 2026-12-04

### Added
- **30 Canonical Accounting Groups**: Expanded standard Chart of Accounts seeding in `sample_data.rs` with `Branch / Divisions`, `Misc. Expenses (ASSET)`, `Suspense A/c`, `Bank OCC A/c`, and `Retained Earnings` for full parity.
- **Audit Trail Search & Date Filtering**: Added search (by voucher/entity/user/summary) and `From`/`To` date range filtering to the MCA Rule 11(g) Edit Log screen (`ui.rs`).
- **Release Changelog**: Added `CHANGELOG.md` and updated release metadata to `0.0.2-alpha`.

### Changed
- **Consistent TCraft Branding**: Replaced all remaining `TallyPrime` references in source comments, UI headings, and documentation with `TCraft` / `Tcraft`.
- **Release Pipeline**: Updated `Cargo.toml` and `.github/workflows/release.yml` default version to `0.0.2-alpha`.

---

## [0.0.1-alpha] - 2026-12-02

### Added
- **SQLite Database Storage & JSON Export/Import** (`sqlite_store.rs`): Persists all workspace and company data in `tcraft.db` (`workspace_meta`, `companies`, `ledgers_index`, `vouchers_index` tables) with full database JSON export and restore.
- **Ind AS & TCraft Visual Analytics Charts** (`charts.rs`): 7 procedural `egui` charts covering Ind AS 1 P&L, Schedule III Balance Sheet composition, Monthly Sales & Purchases, Ind AS 109 Aging Buckets, GST Outward vs. ITC vs. Net Payable, Ind AS 2 Stock Valuation, and Key Financial Ratios.
- **Tcraft Blue & Cream Invoice Templates** (`pdf_export.rs`, `ui.rs`): Added `Tcraft Goods Tax Invoice (Blue & Cream)` and `Tcraft Services Tax Invoice (Blue & Cream)` with live preview and PDF export.
- **Bill-by-Bill Allocation & Aging** (`bill_allocation.rs`): `New Ref`, `Agst Ref`, `Advance`, and `On Account` tracking with `0–30`, `31–60`, `61–90`, and `>90` day Receivables/Payables aging reports.
- **Tally-Compatible XML Import & Export** (`xml_exchange.rs`), **Company Backup/Restore/Delete**, **Accounting Calculator (`Ctrl+N`)** with percentage formulas (`calculator.rs`), **Balance Sheet Schedule III Vertical Format**, **Ledger Statement**, and **Custom Account Groups & UOM**.
- **Ind AS & CA Exam Mathematical Verification Suite** (`ind_as_verification.rs`): 19 automated unit tests verifying double-entry, Ind AS 1/2/7/109, GST/GSTR-3B, CA Intermediate practical problems, charts, and SQLite persistence.
- **Custom Transparent App Icon** (`assets/icon.png`, `assets/icon_512.png`).
