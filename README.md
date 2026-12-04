# TCraft

A cross-platform (macOS, Windows & Linux) Rust desktop accounting, inventory, Indian GST, banking, UPI QR, visual analytics, and multi-template PDF invoicing application built with `eframe` / `egui` and backed by SQLite.

[![Version](https://img.shields.io/badge/Version-0.0.2--alpha-blue.svg)](releases/0.0.2-alpha)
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
- **GST Compliance**: GSTIN validation, automatic Intra-State (`CGST` + `SGST`) vs. Inter-State (`IGST`) tax calculation, HSN summary, `GSTR-1`, `GSTR-3B`, and mock IRN / e-Invoice generation.
- **Multi-Template PDF Invoicing & Live Preview**:
  - `Classic Tax Invoice (TCraft Standard)`
  - `Modern Minimal (Clean Indigo)`
  - `Compact / POS Receipt`
  - `Detailed GST & e-Invoice (IRN + HSN)`
  - `Tcraft Goods Tax Invoice (Blue & Cream)` — blue header banner, cream section/table headers, Consignee/Buyer blocks, dispatch/order grid, HSN/SAC tax analysis, Indian currency words, and UPI QR
  - `Tcraft Services Tax Invoice (Blue & Cream)` — streamlined service invoice layout with `Particulars | SAC | Amount`
- **PDF Invoice Import & Excel Export**: Extract text from PDF invoices into draft Journal vouchers; export invoices and audit working papers to `.xlsx`.
- **Banking & BRS**: Bank account management, CSV bank statement import, auto-reconciliation, spot voucher creation, and BRS PDF export.
- **Ind AS Audit Prep**: Yearly/quarterly Indian Accounting Standards audit checks and PDF/Excel working papers.

### SQLite Storage, Backups & Data Exchange
- **SQLite Database Persistence (`sqlite_store.rs`)**: Stores all workspace and company data in `tcraft.db` (`workspace_meta`, `companies`, `ledgers_index`, and `vouchers_index` tables with structured JSON payloads) and automatically migrates legacy `workspace.json`.
- **Full Database JSON Export & Import**: Export the entire SQLite database (workspace + all 4 SQLite tables) into a single `.json` file and restore/import from JSON under **Company Settings → Identity & Dates**.
- **Tally-Compatible XML Exchange**: Export and import Ledger masters using standard `<ENVELOPE><TALLYMESSAGE><LEDGER>` XML format.
- **Multi-Company & Backups**: Create, switch, backup (JSON), restore, and delete companies.

### Masters, Utilities & Verification
- **Masters Management**: Ledgers (with GSTIN, state, opening balance, and bill-by-bill flag), Stock Items (HSN/SAC, GST %, UOM, godown), Custom Account Groups, Units of Measure, Cost Centres, and Employees/Payroll.
- **Accounting Calculator (`Ctrl+N`)**: Supports operator precedence, parentheses, comma-formatted numbers, and business percentage formulas (e.g., `50000 + 18%`, `12500 - 5%`, `18%`).
- **Keyboard-First Navigation**: `Alt+G` (Go To palette), `Alt+K` (Company Settings), `F3` (Switch Company), `F4`–`F12`, `Alt+F5`/`Alt+F6` (Debit/Credit Note), `Alt+D` (Day Book), `Alt+M` (Masters), `Alt+O` (Bill-wise Outstanding), `Alt+S` (Ledger Statement), `Alt+V` (Visual Analytics Charts), `Alt+B`/`Alt+P`/`Alt+T`/`Alt+R` (Balance Sheet / P&L / Trial Balance / Ratios), `Alt+E` (Edit Log), `Ctrl+A` (Accept & Save), `Ctrl+N` (Calculator), `Esc` (Back).
- **Ind AS & CA Exam Mathematical Verification (`ind_as_verification.rs`)**: 19 automated unit tests verifying algebraic conservation laws across Ind AS 1, Ind AS 2, Ind AS 7, Ind AS 109, GST/GSTR-3B, CA Intermediate Final Accounts & BRS practical problems, charts, and SQLite persistence.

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
│   ├── icon.png                    # 1024×1024 transparent TCraft app icon
│   └── icon_512.png                # 512×512 embedded window/dock icon
├── releases/0.0.2-alpha/
│   ├── TCraft-0.0.2-alpha-macOS.dmg
│   ├── TCraft-0.0.2-alpha-windows-x86_64.exe
│   └── source.zip
└── src/
    ├── main.rs                     # Application entrypoint, window icon & setup
    ├── models.rs                   # Domain structs & enums (Company, Ledger, Voucher, BillAllocation, InvoiceTemplate)
    ├── accounting.rs               # Trial balance, P&L, Balance Sheet, Stock Summary & Ledger Statement
    ├── bill_allocation.rs          # Bill-by-bill reconciliation & Receivables/Payables aging
    ├── charts.rs                   # Ind AS & TCraft procedural egui analytics charts
    ├── sqlite_store.rs             # SQLite persistence (tcraft.db) & full JSON database export/import
    ├── gst.rs                      # GSTIN validation, CGST/SGST/IGST, GSTR-1/3B, Indian currency words
    ├── brs.rs                      # Bank Reconciliation Statement & CSV auto-reconcile
    ├── audit.rs                    # Ind AS audit checks & working papers PDF export
    ├── calculator.rs               # Accounting expression & percentage evaluator
    ├── xml_exchange.rs             # Tally-compatible XML ledger import & export
    ├── pdf_export.rs               # Multi-template PDF invoice (incl. Tcraft Blue & Cream) & report generator
    ├── pdf_import.rs               # PDF invoice text extraction & journal conversion
    ├── excel_export.rs             # Minimal XLSX (OOXML) invoice & audit exporter
    ├── upi.rs                      # NPCI UPI URI & QR code generator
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
# Run all 19 unit & Ind AS verification tests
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
