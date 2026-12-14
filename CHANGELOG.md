# Changelog

All notable changes to **TCraft** are documented in this file.

## [0.0.9-alpha] - 2026-12-14

### Added
- **Consolidated ERP Modular Crates (`app/crates/`)**: Organized ERP domains into dedicated workspace crates (`tcraft-core`, `tcraft-accounting`, `tcraft-inventory`, `tcraft-purchase`, `tcraft-crm`, `tcraft-sales`, `tcraft-pos`, `tcraft-mrp`, `tcraft-hr`, `tcraft-projects`, `tcraft-marketing`, `tcraft-erp-ui`, `tcraft-acct-parity`, `tcraft-tcinventory`, `tcraft-tcproject`) with pure `rust_decimal::Decimal` precision.
- **Scoped ERP Design System (`tcraft-erp-ui`)**: Added Light & Dark Plum/Teal/Pastel KPI theming via `with_erp_theme`, interactive **company-switcher dropdown** in the ERP top navbar, compact **3-group dropdown menus** for **Inventory & WMS** and **Projects & Ops**, and a compact pixel-aligned 7-column visual calendar (`erp_calendar_view`) with `Month`/`Week`/`Day` modes.
- **Accounting & Statutory Parity (`tcraft-acct-parity`)**: Added 28 parity modules covering voucher classes, credit/MSME limits, scenarios, funds/cash flow projections, forex adjustments, dual UoM, price lists, job work (ITC-04), GST recon/annual, TDS FVU, single/daily bank payment limits, EPF ECR/ESIC/PT/IT payroll statutory, edit-log diff, cross-search, backup recovery, and cheque printing.
- **Full Encrypted SMTP & Modern Email Composer (`tcraft-marketing`, `ERP Settings`)**: Added pure-`tokio-rustls`/`rustls` STARTTLS (587) & SSL/TLS (465) email delivery with `AUTH PLAIN`/`AUTH LOGIN`, MIME `multipart/alternative` builder, one-click provider presets (`Gmail`, `Outlook/M365`, `Yahoo`, `Zoho`, `iCloud`, `AWS SES`, `Custom`) inside **ERP → ERP Settings**, and a modern two-pane Email Composer with Desktop/Mobile preview and A/B subject testing.
- **TCinventory Suite (`tcraft-tcinventory`)**: Added hierarchical part categories & BOMs (DFS cycle check, SHA-256 checksum, live `can_build_quantity`, QC templates), stock location tree & exact `StockStatus` codes (`10..=85`) with serialized/bulk mutations & audit trail, FEFO/FIFO build orders with QC gate & exact unit costing, supplier price breaks, partial PO receipts, multi-shipment SOs, RMA returns, transfers, QR barcode parser, 3 SQLite index tables, 6 MCP tools, and fully inline-editable UI screens.
- **TCProject Suite (`tcraft-tcproject`)**: Added hierarchical projects & work packages with role-gated workflow transitions & journal diffs, bottom-up rollups, 11-type dependency relations with cycle check, working-day calendar, procedural `egui::Painter` Gantt/CPM auto-scheduler, effective-dated rates, budgets & GST invoice bridge, WIP-limited agile Kanban boards, sprints/burndown, timeboxed meetings, 2 SQLite index tables, 6 MCP tools, and a modern 3-zone inline-editable UI with slide-over Inspector.
- **Open Food Facts Barcode Lookup**: Integrated API lookup via `openfoodfacts-rust` into product/master management.

### Fixed & Changed
- **ERP Settings Consolidation**: Moved ERP configuration (SMTP Setup, RBAC/MFA/Record Rules) under **ERP → ERP Settings**.
- **Company Switcher in ERP Navbar**: Converted the static company label in `erp_top_navbar` into an interactive company-switcher dropdown.
- **Calendar UI/UX**: Rebuilt `erp_calendar_view` with exact pixel-aligned cell geometry, 4–6 dynamic week rows, clipped single-line event pills, tooltips, and matched-height filter sidebar.
- **ERP UI Editability & Button Fixes**: Audited and fixed Add/New buttons and inline persistence across HR, Projects, Inventory, PO/SO/RMA/Transfers, Pricing, CRM, Sales, Purchase, MRP, and Marketing, backed by headless `egui` pointer-click tests.
- **Zero Forbidden References**: Verified zero legacy competitor references across `app/src/` and `app/crates/`.

---

## [0.0.8-alpha] - 2026-12-09

### Added
- **Font Size & Content / UI Size Engine (`theme_engine.rs`, `ui_engine.rs`, `ui.rs`)**: Added independent **Font Size** (`10px–22px` / `0.75x–1.60x`) and **Content / UI Size** (`0.75x–1.50x`) scaling, `UiSizePreset` (`Compact`, `Standard`, `Comfortable`, `Large`, `ExtraLarge`), quick top-bar **🎨 Theme** size controls, and automatic control-height clamping so text never clips at large sizes.
- **Expanded MCP Server (`mcp.rs`)**: Expanded from 12 to **24 tools** including `search_hsn_sac`, `pos_lookup_barcode`, `create_pos_sale`, `list_ledgers_and_stock`, `evaluate_calculator`, `get_bill_aging`, `export_ledgers_xml`, `build_whatsapp_invoice_share`, `get_ui_settings`, `update_ui_settings`, `get_lan_status`, and `audit_ui_layout`.
- **Employee Onboarding View Modal (`ui.rs`)**: Added a **👁 View** button on every enrolled employee row in Payroll to inspect all onboarded statutory, banking, and salary details (`PAN`, `UAN`, `ESI Number`, `Bank Account`, `IFSC`, `Basic`, `HRA`, `Conveyance`, `EPF`, `ESIC`, `PT`, `TDS`).
- **Bill-Wise Outstanding & Aging Sample Data (`sample_data.rs`, `bill_allocation.rs`)**: Seeded sample `NewRef` and `AgstRef` allocations across default Sales/Purchase/Receipt vouchers so Bills Receivable (`₹ 89,390.00`) and Bills Payable (`₹ 122,720.00`) populate out of the box, with aging bucket tests.
- **macOS x86_64 (Intel) Support (`.github/workflows/release.yml`)**: Added `x86_64-apple-darwin` release `.dmg` builds alongside `aarch64-apple-darwin` (Apple Silicon), Windows `x86_64`, and Linux `x86_64`.

### Fixed & Changed
- **Scrollable & Scaled Shortcut Sidebar (`ui.rs`)**: Wrapped the Left/Right shortcut bar in `ScrollArea::vertical()` and scaled its width dynamically with UI/Font size.
- **Startup Textbox Sizing Glitch (`main.rs`, `ui_engine.rs`, `ui.rs`)**: Applied fonts and theme spacing before frame 1 inside `eframe::run_native` setup and replaced all bare `text_edit_singleline` fields with content-appropriate `sized_textbox` / `desired_width` widths (including Bank Account and Employee Payroll forms).
- **WhatsApp PDF Sharing (`whatsapp_share.rs`, `ui.rs`)**: Stopped opening Finder over WhatsApp; now exports the PDF (auto-creating missing folders), copies the `.pdf` file to the macOS clipboard (`Cmd+V` in chat), and launches WhatsApp Desktop (`whatsapp://`) or `wa.me` directly.
- **Revoked Token Cleanup (`ui.rs`)**: Added a **🗑 Delete** button for revoked Remote Access tokens.
- **Verification**: Expanded automated test suite to **50 passing tests** with **zero crate compiler warnings**.

---

## [0.0.7-alpha] - 2026-12-08

### Added
- **Point of Sale (POS) & Barcode Scanning (`pos.rs`, `ui.rs`)**: Added full POS Billing mode with item catalog, barcode lookup & scanner input, cart/tender/change calculation, shift open/close reconciliation, and compact POS receipt PDF export.
- **LAN Sync, Browser Reports & Remote/Cloud Connectors (`lan_sync.rs`, `cloud_sync.rs`, `api_server.rs`)**: Added LAN server binding (`0.0.0.0:8787`), physical NIC IP priority detection, Remote Access Token grants (`Admin`/`Accountant`/`Auditor`/`Viewer`, Read-Only mode), live HTML Browser Reports (`/reports`, Balance Sheet, P&L, Trial Balance, GST, Day Book, Invoice Print), and Remote DB / Cloud Sync connectors.
- **WhatsApp Invoice & PDF Sharing (`whatsapp_share.rs`, `ui.rs`)**: Added `wa.me` invoice summary sharing, WhatsApp Business Cloud API text & PDF document upload (`send_whatsapp_cloud_pdf`), and OS file manager PDF reveal.
- **Full 22,616-Code Indian GST HSN/SAC Directory (`hsn_sac.rs`, `assets/hsn_sac_master.csv`)**: Embedded the complete Indian GST HSN & SAC master catalog (`01`–`99`) with instant search during Stock Item creation and editing.
- **Navigation, Multi-Tasking & UI Engine (`ui_engine.rs`, `ui.rs`)**: Added `Alt+G` (Go To), `Ctrl+G` (Switch To), `Ctrl+I` (More Details), Multi-Tasking open tabs, Saved Report Views, automatic focus on the first textbox of each tab, and a reusable `ui_engine.rs` layout/modal helper layer.
- **Open-Source Font Engine (`font_engine.rs`, `assets/fonts/`)**: Bundled Inter, IBM Plex Sans, JetBrains Mono, and Noto Sans fonts with custom `.ttf`/`.otf` loading.
- **Role-Based Authentication (`auth.rs`)**: Added multi-user authentication with `Admin`, `Accountant`, `Auditor`, and `Viewer` roles and Setup Wizard.

### Security & Changed
- **Strong Cryptography & Key Derivation (`auth.rs`, `backup_scheduler.rs`)**: Upgraded password hashing and `.tcbak` sealed backup key derivation to **PBKDF2-HMAC-SHA256 (100,000 iterations)** with OS CSPRNG (`OsRng`) salts/nonces (`TCBAK2`, backward-compatible with `TCBAK1`) and constant-time comparison (`constant_time_eq`).
- **API, LAN & Webhook Hardening (`api_server.rs`, `mcp.rs`, `sqlite_store.rs`)**: Enforced **fail-closed LAN token authentication**, write-role checks, and **HMAC-SHA256** canonical webhook signatures with replay protection; redacted secrets in LAN `/api/v1/workspace` responses and SQLite JSON exports; added `/mcp` `Host` header validation and export path confinement.
- **UI RBAC & Injection Neutralization (`ui.rs`, `excel_export.rs`, `xml_exchange.rs`, `whatsapp_share.rs`, `pdf_export.rs`, `pdf_import.rs`, `upi.rs`)**: Gated admin operations behind `is_current_user_admin()`, masked remote tokens, neutralized Excel formula injection (`=`, `+`, `-`, `@`, `\t`, `\r`), fixed single-pass XML unescaping, and hardened file/URL/float validation.
- **Verification Suite**: Expanded automated unit & verification tests to **48 passing tests**.

---

## [0.0.6-alpha] - 2026-12-05

### Added
- **ERP Compliance Suite (`erp_extensions.rs`, `ui.rs`)**: Added **TDS & TCS** deduction engine (Sections `194C`, `194J`, `194H`, `194I`, `194Q`, `206C(1H)`), **Budgets & Variance Analysis**, **Cost Centre** allocations, **Interest Calculation**, **POS** mode, and **Financial Year Split** (`Screen::ErpCompliance`).
- **Logistics, Batches & Multi-Currency (`logistics.rs`, `ui.rs`)**: Added Lorry Receipt (LR) / Consignment tracking, Trip profitability & auto-invoice conversion, Batch/Expiry inventory tracking, and Multi-Currency Forex gain/loss computation (`Screen::LogisticsErp`).
- **Expanded Verification Suite**: Added unit tests for ERP extensions and Logistics ERP, bringing the suite to **37 passing tests**.

### Changed
- **Compact Top Menu Bar & Legible GSTIN Badge (`ui.rs`)**: Reorganized top menus into `Company`, `Vouchers`, `Compliance`, `ERP`, and `Tools` with tighter spacing, compact `🔍 Go To`, `❓ Help`, and `🎨` theme controls, and a high-contrast monospace `GSTIN: <number> (<state>)` badge next to the company switcher.
- **Branding Audit**: Verified zero `TallyPrime` references across source code and documentation.

---

## [0.0.5-alpha] - 2026-12-05

### Added
- **Help Center, Ind AS Procedures & CA Practice Guide (`help_guide.rs`, `F1`)**: Searchable in-app documentation covering all TCraft features, Accounting Workflows, Ind AS 1/2/7/109/115/19 procedures, and Chartered Accountant workflows (Tax Audit Form 3CD, Sec 40A(3), Sec 43B(h), SA 520 analytical ratios, GST reconciliation, and ICAI BRS).
- **In-App MCP Server Start/Stop (`mcp.rs`, `ui.rs`)**: Added `McpServerHandle` (`POST /mcp`, `GET /mcp/health` on `:8788`) with Start/Stop UI controls and `start_webhook_server` / `stop_webhook_server` MCP tools (11 tools total).
- **Interactive Analytics Charts (`charts.rs`, `ui.rs`)**: Added hover tooltips, click-to-pin/unpin bar & segment selection, category filter tabs, High->Low / Low->High bar sorting, and interactive chart height scaling.
- **Cheque Book Management & Modes (`brs.rs`, `models.rs`, `ui.rs`)**: Added `ChequeBookRange` (`from_no`–`to_no`), `BankTransactionType` (`Cheque`, `ATM`, `Card`, `e-Fund Transfer`, `Cash`), auto-next cheque numbering, out-of-range / last-5-leaves / final-leaf validation, and Cheque Register partition view.
- **Inclusive GST Reverse-Tax, PAN Validation & Shortcuts (`gst.rs`, `ui.rs`)**: Added `split_inclusive_gst`, `F12: Rate Inclusive of GST` toggle in Voucher Entry, `validate_pan_constitution`, `Alt+X` (`cancel_voucher`), and `Ctrl+F3` (`shut_company`).
- **Lean 4 Mathematical Specification & End-to-End Suite (`proofs/TCraftInvariants.lean`, `test_md_suite.rs`)**: Formalized 6 core accounting/GST/inventory/bill-wise/cheque-leaf theorems and expanded automated tests to **35 passing tests**.

### Fixed
- **Bill-Wise Advance Routing (`bill_allocation.rs`)**: Fixed `get_receivables_ageing_report` and `get_payables_ageing_report` so `Advance` (`Cr`) balances on Debtors route to **Bills Payable** and `Dr` balances route to **Bills Receivable**.
- **All 25 Financial Ratios UI (`ui.rs`)**: Displayed all 25 ratios on explicit numbered rows (`1.`–`25.`).

---

## [0.0.4-alpha] - 2026-12-05

### Added
- **Theme & Rearrangeable Layout Engine (`theme_engine.rs`)**: Added 5 built-in themes (**TCraft Classic**, **Frappe Books**, **TCraft-Z**, **TCraft-Q**, **TCraft-O**) with **Light & Dark** variants for every theme, rearrangeable panels (Top/Bottom Menu Bar, Left/Right/Top/Hidden Shortcuts Bar, Bottom/Top/Hidden Status Bar), reorderable Gateway sections & KPI tiles, swapped menu columns, color pickers, corner radius & font scale sliders, persisted in SQLite (`workspace_meta.theme_json`).
- **Comprehensive Ratio Analysis (`accounting.rs`, `ui.rs`, `charts.rs`)**: Expanded to 25 financial ratios across Liquidity, Solvency & Leverage, Profitability, and Efficiency/Turnover & Working Capital Cycle (`Cash Ratio`, `Operating Profit %`, `ROA %`, `ROCE %`, `Stock/Debtors/Creditors Turnover` & days, `Cash Conversion Cycle`, `Fixed/Total Assets Turnover`).
- **Graceful Stop Axum Webhook Server (`api_server.rs`, `ui.rs`)**: Added `ApiServerHandle::stop()` with `tokio::sync::oneshot` graceful shutdown and `⏹ Stop Webhook API` buttons in the Top Bar and Company Settings.

### Changed
- **TCraft XML Import & Export (`xml_exchange.rs`, `ui.rs`)**: Migrated ledger XML import/export from legacy Tally XML tags to native `<TCRAFT_ENVELOPE><TCRAFTREQUEST><TCRAFTMESSAGE><LEDGER>` format (`TCraft_Ledgers.xml`).
- **Verification Suite**: Expanded automated unit tests to **28 passing tests** with zero compiler warnings.

---

## [0.0.3-alpha] - 2026-12-04

### Added
- **Banking & GST Websites Settings (`Company Settings -> Banking & GST Websites`)**: Added persisted `PortalSettings` on `Company` and `portal_url` on `BankAccount` for configuring GST Portal, e-Invoice (IRP), e-Way Bill, GST IMS Sync API, GSP credentials, Corporate/NetBanking websites (with HDFC, ICICI, SBI, Axis, Kotak presets), Open Banking API, and PrimeBanking Webhook port/secret/callback URL, with one-click `🔗 Open` portal buttons and quick links from **GST Returns** and **Banking**.
- **Native JSON API & PrimeBanking Async Webhooks (`api_server.rs`)**: Added `axum` REST endpoints (`GET /health`, `GET/POST /api/v1/ledgers`, `GET/POST /api/v1/vouchers`, `GET /api/v1/reports/financials`, `POST /api/v1/webhooks/bank`) and a `tokio::sync::mpsc` background worker with HMAC-SHA256 signature verification and automatic voucher reconciliation.
- **Resilient GST & IMS Sync Queue (`gst_ims.rs`)**: Added SQLite-backed `gst_ims_queue` state machine (`Pending`, `RetryScheduled`, `Synced`, `Rejected`) with `reqwest` retry/backoff and non-blocking UI sync (`spawn_ims_sync_thread`).
- **SmartFind Universal Search (`smart_find.rs`)**: Added trigram + inverted-index fuzzy search across Ledgers, Vouchers, Stock Items, and Employees wired into `Alt+G` (Go To).
- **Pausable Chunked DB Migration (`sqlite_store.rs`)**: Added `migration_state` tracking (`last_migrated_rowid`, `processed_rows`, `total_rows`) for resumable chunked migrations.
- **Sealed Encrypted Backups (`backup_scheduler.rs`)**: Added Gzip (`flate2`) + AES-256-GCM (`aes-gcm` + `sha2`) `.tcbak` backup creation, restore, and tamper detection.
- **Core Engine Optimizations (`accounting.rs`)**: Added `rayon` parallel aggregation in `compute_financials` and lock-free `dashmap::DashMap` `LedgerBalanceCache`.

### Changed
- **API & Webhook Configuration**: `spawn_api_server_thread` now uses the company's configured `webhook_port` and `webhook_secret` instead of hardcoded defaults.
- **Verification Suite**: Expanded automated unit tests from 19 to 26 passing tests, compiling with zero warnings.

---

## [0.0.2-alpha] - 2026-12-04

### Added
- **30 Canonical Accounting Groups**: Expanded standard Chart of Accounts seeding in `sample_data.rs` with `Branch / Divisions`, `Misc. Expenses (ASSET)`, `Suspense A/c`, `Bank OCC A/c`, and `Retained Earnings` for full parity.
- **Audit Trail Search & Date Filtering**: Added search (by voucher/entity/user/summary) and `From`/`To` date range filtering to the MCA Rule 11(g) Edit Log screen (`ui.rs`).
- **Release Changelog**: Added `CHANGELOG.md` and updated release metadata to `0.0.2-alpha`.

### Changed
- **Consistent TCraft Branding**: Standardized all UI headings, source comments, and documentation to `TCraft` / `Tcraft`.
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
