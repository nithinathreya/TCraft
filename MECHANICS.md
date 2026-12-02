# Mechanics & Accounting Rules Reference

> **Note on Decompilation**: `core_target_open`, `native_strings_find`, and `native_function_pseudocode` are not available in this session's toolset. Additionally, `capture/README.md` notes that `/Applications/Frappe Books.app` is an Electron application whose logic resides in `Contents/Resources/app.asar` and that Ghidra could not run on this machine. All values below are derived from the TCraft feature specification, Indian GST standards, and NPCI UPI specifications.

## 1. Indian GST & Tax Rules (`src/gst.rs`)
- **GSTIN Format**: 15 characters (`2-digit State Code` + `10-char PAN` + `1-char Entity` + `'Z'` + `1-char Checksum`).
- **Intra-State vs Inter-State**:
  - Intra-State (`company.state_code == place_of_supply_code`): GST splits 50/50 into `CGST` and `SGST/UTGST`.
  - Inter-State (`company.state_code != place_of_supply_code`): GST applies 100% as `IGST`.
- **Rounding**: Line taxable values, CGST, SGST, IGST, Cess, and totals are rounded to 2 decimal places (`round2`).
- **Indian Numbering System**: Invoice totals are converted to words using `Crore` (10^7), `Lakh` (10^5), `Thousand` (10^3), `Hundred` (10^2) and `Paise`.

## 2. Double-Entry Accounting (`src/accounting.rs`)
- **Active Vouchers**: Excludes `is_optional` and `is_cancelled` vouchers, and excludes `is_post_dated` vouchers unless `include_post_dated` is enabled.
- **Stock Valuation**: Weighted-average rate (`(opening_value + inward_value) / (opening_qty + inward_qty)`).

## 3. UPI Payment QR (`src/upi.rs`)
- **URI Format**: `upi://pay?pa=<upi_id>&pn=<merchant_name>&tr=<invoice_no>&tn=<note>&am=<amount>&cu=INR`
- **Error Correction**: QR Level `M`, quiet zone `2` modules.

## 4. Keyboard Shortcuts (`src/ui.rs`)
- `Alt+G`: Go To command palette
- `Alt+K`: Company Settings
- `F3`: Switch active company
- `F4`–`F9`: Contra, Payment, Receipt, Journal, Sales, Purchase
- `F10`: All Voucher Types
- `F11` / `F12`: Company Features / Security & Audit
- `Ctrl+A`: Accept & Save Voucher
- `Ctrl+H`: Cycle Voucher Mode (`Item Invoice` / `Accounting Invoice` / `As Voucher`)
- `Ctrl+T` / `Ctrl+L`: Toggle Post-Dated / Optional
- `Ctrl+N`: Toggle Calculator
