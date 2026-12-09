# TCraft

A cross-platform (macOS, Windows & Linux) Rust desktop accounting, inventory, Indian GST, banking, UPI QR, visual analytics, and multi-template PDF invoicing application built with `eframe` / `egui` and backed by SQLite.

[![Version](https://img.shields.io/badge/Version-0.0.8--alpha-blue.svg)](releases/0.0.8-alpha)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Changelog](https://img.shields.io/badge/Changelog-CHANGELOG.md-brightgreen.svg)](CHANGELOG.md)

---

## Features

### Double-Entry Accounting & Vouchers
- **Voucher Types**: Contra (`F4`), Payment (`F5`), Receipt (`F6`), Journal (`F7`), Sales (`F8`), Purchase (`F9`), Debit Note (`Alt+F5`), Credit Note (`Alt+F6`), Delivery Note, Receipt Note, Sales/Purchase Orders, Stock Journal, Physical Stock, and Payroll (`F10` for all voucher types).
- **Voucher Modes**: Cycle between `Item Invoice`, `Accounting Invoice`, and `As Voucher` (`Ctrl+H`), plus Post-Dated (`Ctrl+T`) and Optional (`Ctrl+L`) toggles.
- **Day Book & Edit Log**: Chronological voucher register with drill-down editing and an MCA Rule 11(g) audit trail (`EditLogEntry`) with search and date-range filtering.
- **Bill-by-Bill Allocation & Aging**: Track `New Ref`, `Agst Ref`, `Advance`, and `On Account` bill references on vouchers, with Receivables & Payables Aging reports across `0–30`, `31–60`, `61–90`, and `>90` day overdue buckets.

### Financial Reporting & Visual Analytics (Ind AS / TCraft)
- **Balance Sheet**: Switchable **Horizontal T-Format** and **Vertical Schedule III** format.
- **Profit & Loss Account**: Itemised Trading Account (Opening/Closing Stock, Purchases, Direct Expenses/Incomes, Gross Profit) and Income Statement (Indirect Expenses/Incomes, Net Profit).
- **Trial Balance & Ledger Account Statement**: Opening, period, and closing Debit/Credit balances across all ledgers, plus chronological ledger statements with counter-ledger particulars and running balances.
- **Ratio Analysis**: Working Capital, Current Ratio, Quick / Acid-Test Ratio, Debt-to-Equity Ratio, Gross Profit %, Net Profit %, Return on Investment (ROI) %, Working Capital Turnover, and JSON report export.
- **Visual Analytics & Charts (`charts.rs`)**: Procedural `egui` charts for:
  1. Ind AS 1 — Trading & Profit & Loss Breakdown
  2. Schedule III — Assets vs. Liabilities & Equity Composition
  3. Ind AS 7 / TCraft Monthly Summary — Monthly Sales Turnover & Purchases
  4. Ind AS 109 — Receivables & Payables Aging Buckets (`0–30`, `31–60`, `61–90`, `>90` days)
  5. GST Compliance — Outward Tax vs. Eligible ITC vs. Net Payable (`CGST`, `SGST`, `IGST`, `Cess`)
  6. Ind AS 2 — Closing Stock Valuation by Item
  7. Key Financial Ratios
- **Group Company Consolidation**: Multi-company consolidated view.

### Indian GST, Invoicing & Banking
- **GST Compliance & IMS Queue (`gst.rs`, `gst_ims.rs`)**: GSTIN validation, automatic Intra-State (`CGST` + `SGST`) vs. Inter-State (`IGST`) tax calculation, HSN summary, `GSTR-1`, `GSTR-3B`, mock IRN / e-Invoice generation, and a resilient SQLite-backed GST/IMS sync queue with `reqwest` retry/backoff.
- **Multi-Template PDF Invoicing & Live Preview**:
  - `Classic Tax Invoice (TCraft Standard)`
  - `Modern Minimal (Clean Indigo)`
  - `Compact / POS Receipt`
  - `Detailed GST & e-Invoice (IRN + HSN)`
  - `Tcraft Goods Tax Invoice (Blue & Cream)` — blue header banner, cream section/table headers, Consignee/Buyer blocks, dispatch/order grid, HSN/SAC tax analysis, Indian currency words, and UPI QR
  - `Tcraft Services Tax Invoice (Blue & Cream)` — streamlined service invoice layout with `Particulars | SAC | Amount`
- **PDF Invoice Import & Excel Export**: Extract text from PDF invoices into draft Journal vouchers; export invoices and audit working papers to `.xlsx` (with formula-injection neutralization).
- **WhatsApp Invoice & PDF Sharing (`whatsapp_share.rs`)**: Share formatted GST invoice summaries via `wa.me` or upload & send PDF invoices directly via WhatsApp Business Cloud API.
- **Banking, BRS, Cheque Books & PrimeBanking Webhooks (`brs.rs`, `api_server.rs`)**: Bank account management (with per-bank NetBanking URLs & UPI QR), Cheque Book range validation, auto-next cheque numbering, Cheque Register (`Available`/`Issued`/`Cancelled`), `Cheque`/`ATM`/`Card`/`e-Fund Transfer` modes, CSV bank statement import, auto-reconciliation, spot voucher creation, BRS PDF export, and an `axum` + `tokio::sync::mpsc` webhook listener.
- **Banking & GST Websites Configuration**: Dedicated **Company Settings (`Alt+K`) → `🌐 Banking & GST Websites`** tab to configure and launch GST Portal, e-Invoice (IRP), e-Way Bill, GST IMS API, GSP credentials, Corporate/NetBanking portals (with quick presets), and Webhook listener settings.
- **Ind AS Audit Prep**: Yearly/quarterly Indian Accounting Standards audit checks and PDF/Excel working papers.

### SQLite Storage, Backups & Data Exchange
- **SQLite Database Persistence, Chunked Migration & Encrypted Backups (`sqlite_store.rs`, `backup_scheduler.rs`)**: Stores all workspace and company data in `tcraft.db` (`workspace_meta`, `companies`, `ledgers_index`, `vouchers_index`, and `migration_state` tables) with pausable chunked migrations, full JSON export/import, and `.tcbak` (Gzip + AES-256-GCM) sealed backups.
- **Full Database JSON Export & Import**: Export the entire SQLite database (workspace + all 4 SQLite tables) into a single `.json` file and restore/import from JSON under **Company Settings → Identity & Dates**.
- **TCraft XML Exchange**: Export and import Ledger masters using native `<TCRAFT_ENVELOPE><TCRAFTMESSAGE><LEDGER>` XML format (`TCraft_Ledgers.xml`).
- **Multi-Company & Backups**: Create, switch, backup (JSON), restore, and delete companies.

### Masters, Utilities & Verification
- **Masters & 22,616-Code HSN/SAC Directory (`hsn_sac.rs`)**: Ledgers (with GSTIN, state, opening balance, and bill-by-bill flag), Stock Items (searchable 22,616-code Indian GST HSN/SAC lookup, Barcode, GST %, UOM, godown), Custom Account Groups, Units of Measure, Cost Centres, and Employees/Payroll.
- **Point of Sale (POS) & Barcode Scanning (`pos.rs`)**: Dedicated POS billing screen with barcode lookup & scanner input, cart/tender/change calculation, shift reconciliation, and compact receipt PDFs.
- **LAN Sync, Browser Reports & Remote/Cloud Sync (`lan_sync.rs`, `cloud_sync.rs`, `api_server.rs`)**: Token-authenticated LAN workspace sync, live HTML Browser Reports (`/reports`), and Remote DB / Cloud Sync connectors.
- **Accounting Calculator (`Ctrl+N`)**: Supports operator precedence, parentheses, comma-formatted numbers, and business percentage formulas (e.g., `50000 + 18%`, `12500 - 5%`, `18%`).
- **Keyboard-First Navigation & Multi-Tasking (`ui_engine.rs`)**: `Alt+G` (Go To), `Ctrl+G` (Switch To / open tabs), `Ctrl+I` (More Details), Saved Report Views, auto-focus on first textbox per tab, `Alt+K` (Company Settings), `F3` (Switch Company), `F4`–`F12`, `Alt+F5`/`Alt+F6` (Debit/Credit Note), `Alt+D` (Day Book), `Alt+M` (Masters), `Alt+O` (Bill-wise Outstanding), `Alt+S` (Ledger Statement), `Alt+V` (Visual Analytics Charts), `Alt+B`/`Alt+P`/`Alt+T`/`Alt+R` (Balance Sheet / P&L / Trial Balance / Ratios), `Alt+E` (Edit Log), `Ctrl+A` (Accept & Save), `Ctrl+N` (Calculator), `Esc` (Back).
- **Security & Role-Based Access Control (`auth.rs`, `backup_scheduler.rs`)**: Multi-user RBAC (`Admin`, `Accountant`, `Auditor`, `Viewer`), **PBKDF2-HMAC-SHA256** (100,000 iterations) + OS CSPRNG salts/nonces (`TCBAK2` sealed backups), fail-closed LAN token auth, **HMAC-SHA256** webhook verification with replay protection, and secret-redacted JSON/LAN exports.
- **SmartFind Universal Search (`smart_find.rs`)**: Sub-millisecond trigram & inverted-index fuzzy search across Ledgers, Vouchers, Stock Items, and Employees inside `Alt+G` (Go To).
- **Core Engine Optimizations (`accounting.rs`)**: `rayon` parallel aggregation and `dashmap::DashMap` concurrent ledger balance caching.
- **Theme, Font & Rearrangeable Layout Engine (`theme_engine.rs`, `font_engine.rs`)**: Switch between **TCraft Classic**, **Frappe Books**, **TCraft-Z**, **TCraft-Q**, and **TCraft-O** (each with Light & Dark modes), bundled open-source fonts (Inter, IBM Plex Sans, JetBrains Mono, Noto Sans), and rearrangeable panels/colors in **Company Settings → `🎨 Theme & Layout Studio`**.
- **Help Center, Ind AS & CA Practice Guide (`help_guide.rs`, `F1`)**: Built-in searchable reference covering all app features, Ind AS 1/2/7/109/115/19 accounting procedures, and CA/ICAI workflows (Form 3CD, Sec 40A(3), Sec 43B(h), SA 520, GST audit).
- **Built-in MCP Server (`mcp.rs`)**: Start/Stop in-app HTTP MCP server (`:8788/mcp`) or `tcraft --mcp` stdio JSON-RPC 2.0 with 11 AI tools.
- **ERP Compliance & Logistics (`erp_extensions.rs`, `logistics.rs`)**: TDS/TCS deduction engine (`194C`, `194J`, `194H`, `194I`, `194Q`, `206C(1H)`), Budgets & variance, Cost Centres, Interest calculation, FY Split, Lorry Receipts (LR), Trip profitability, Batch/Expiry tracking, and Multi-Currency Forex gain/loss.
- **Lean 4 Mathematical Spec & 50 Automated Tests (`proofs/TCraftInvariants.lean`, `test_md_suite.rs`, `ind_as_verification.rs`)**: Formal Lean 4 theorem definitions and 50 passing unit tests covering Ind AS, GST, Ratio Analysis, Bill-wise installments/advances/aging, Cheque Book leaf partitions, ERP Compliance, Logistics, POS, HSN/SAC, Auth, SmartFind, Theme/Font/UI-Size Engines, Axum API, MCP (24 tools), and SQLite persistence.

---

## Project Structure

```text
app/
├── Cargo.toml
├── CHANGELOG.md
├── LICENSE
├── README.md
├── .cargo/
│   └── config.toml                 # Cross-compilation linker config (mingw-w64)
├── .github/workflows/
│   └── release.yml                 # CI workflow for .exe, .dmg, and .AppImage
├── assets/
│   ├── fonts/                      # Bundled Inter, IBM Plex Sans, JetBrains Mono & Noto Sans fonts
│   ├── hsn_sac_master.csv          # Complete 22,616-code Indian GST HSN & SAC directory
│   ├── icon.png                    # 1024×1024 transparent TCraft app icon
│   └── icon_512.png                # 512×512 embedded window/dock icon
├── proofs/
│   └── TCraftInvariants.lean       # Formal Lean 4 mathematical invariant specification
└── src/
    ├── main.rs                     # Application entrypoint, window icon & setup
    ├── auth.rs                     # PBKDF2-HMAC-SHA256 auth, OS CSPRNG, HMAC & RBAC
    ├── models.rs                   # Domain structs & enums (Company, PortalSettings, BankAccount, Voucher)
    ├── accounting.rs               # Rayon-parallel Trial balance, P&L, Balance Sheet, Stock & Ledger Statement
    ├── api_server.rs               # Axum JSON API, Browser Reports, LAN sync & HMAC-SHA256 bank webhooks
    ├── backup_scheduler.rs         # Gzip + AES-256-GCM + PBKDF2 (.tcbak) sealed encrypted backups
    ├── bill_allocation.rs          # Bill-by-bill reconciliation & Receivables/Payables aging
    ├── charts.rs                   # Ind AS & TCraft procedural egui analytics charts
    ├── cloud_sync.rs               # Remote DB & Cloud Connector sync helpers
    ├── lan_sync.rs                 # Local LAN IP priority detection & peer workspace sync
    ├── sqlite_store.rs             # SQLite persistence (tcraft.db), chunked migrations & JSON export/import
    ├── gst.rs                      # GSTIN validation, CGST/SGST/IGST, GSTR-1/3B, Indian currency words
    ├── gst_ims.rs                  # Resilient SQLite-backed GST/IMS sync queue with reqwest retry/backoff
    ├── hsn_sac.rs                  # 22,616-code Indian GST HSN/SAC catalog & search
    ├── help_guide.rs               # Searchable Help Center, Ind AS & CA Practice Guide (F1)
    ├── smart_find.rs               # Trigram & inverted-index fuzzy search (Alt+G)
    ├── font_engine.rs              # Bundled & custom TTF/OTF font loader
    ├── theme_engine.rs             # Multi-theme (Light/Dark) & rearrangeable layout engine
    ├── ui_engine.rs                # Reusable UI modal, tab-focus & layout primitives
    ├── brs.rs                      # Bank Reconciliation Statement & CSV auto-reconcile
    ├── erp_extensions.rs           # TDS/TCS, Budgets, Cost Centres, Interest & FY Split
    ├── logistics.rs                # Lorry Receipts (LR), Trip profitability, Batches & Multi-Currency
    ├── pos.rs                      # Point of Sale (POS) cart, barcode lookup, tender & shift reconciliation
    ├── audit.rs                    # Ind AS audit checks & working papers PDF export
    ├── calculator.rs               # Accounting expression & percentage evaluator
    ├── xml_exchange.rs             # TCraft XML ledger import & export
    ├── pdf_export.rs               # Multi-template PDF invoice (incl. Tcraft Blue & Cream) & report generator
    ├── pdf_import.rs               # PDF invoice text extraction & journal conversion
    ├── excel_export.rs             # Minimal XLSX (OOXML) invoice & audit exporter
    ├── upi.rs                      # NPCI UPI URI & QR code generator
    ├── whatsapp_share.rs           # WhatsApp wa.me & Cloud API PDF/message sharing
    ├── mcp.rs                      # MCP server integration
    ├── sample_data.rs              # Workspace persistence, company seeder, backup & restore
    ├── ind_as_verification.rs      # Ind AS & CA exam mathematical invariant test suite
    └── ui.rs                       # egui/eframe desktop UI & keyboard routing
```

---

## Getting Started

### Prerequisites
- [Rust toolchain](https://www.rust-lang.org/tools/install) (Edition 2021)
- For Windows `.exe` cross-compilation on macOS: `mingw-w64` and `rustup target add x86_64-pc-windows-gnu`

### Build, Test & Run
```bash
# Run all 50 unit & verification tests
cargo test

# Build release binary
cargo build --release

# Run the desktop application
cargo run --release

# Cross-compile Windows .exe (from macOS with mingw-w64)
cargo build --release --target x86_64-pc-windows-gnu
```

---

## License

This project is licensed under the [MIT License](LICENSE).
