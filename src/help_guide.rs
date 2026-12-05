//! TCraft Help Center & Indian Accounting Standards (Ind AS) Procedures Guide

use eframe::egui::{self, Color32, RichText, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpCategory {
    All,
    Features,
    Workflows,
    IndAsProcedures,
    CaPractice,
    ComplianceAndApi,
}

impl HelpCategory {
    pub fn all() -> &'static [Self] {
        &[
            Self::All,
            Self::Features,
            Self::Workflows,
            Self::IndAsProcedures,
            Self::CaPractice,
            Self::ComplianceAndApi,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::All => "All Topics",
            Self::Features => "App Features & Functions",
            Self::Workflows => "Accounting Workflows",
            Self::IndAsProcedures => "Ind AS Procedures",
            Self::CaPractice => "CA & ICAI Practice",
            Self::ComplianceAndApi => "GST, Audit, MCP & API",
        }
    }
}

pub struct HelpEntry {
    pub category: HelpCategory,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub steps: &'static [&'static str],
}

pub fn all_help_entries() -> &'static [HelpEntry] {
    &[
        HelpEntry {
            category: HelpCategory::Features,
            title: "Gateway of TCraft & SmartFind Universal Search (Alt+G)",
            subtitle: "Central dashboard, KPI tiles, and sub-millisecond trigram search across all records.",
            steps: &[
                "• Gateway displays 4 live KPI tiles (Sales Turnover, Net Profit, Cash & Bank, Net GST Payable) and quick links to Masters, Vouchers, and Statutory Reports.",
                "• Press Alt+G from anywhere to open SmartFind: type partial ledger names, voucher numbers, GSTINs, stock items, HSN codes, or employee names.",
                "• Press Esc to navigate back through screen history; press Ctrl+N to toggle the built-in Accounting Calculator (supports expressions like 50000 + 18%).",
            ],
        },
        HelpEntry {
            category: HelpCategory::Features,
            title: "Masters Management & TCraft XML Exchange (Alt+M)",
            subtitle: "30 Canonical Accounting Groups, Ledgers, Stock Items, Units (UOM), Cost Centres, and TCraft XML.",
            steps: &[
                "• Ledgers: Create/manage accounts under 30 canonical groups with GSTIN, State Code, Opening Balance (Dr/Cr), Bill-by-Bill flag, and Bank Account flag.",
                "• Stock Items: Define inventory items with HSN/SAC, GST %, Unit of Measure (UOM), Opening Qty/Rate, and Godown.",
                "• TCraft XML: Export all ledgers to TCraft_Ledgers.xml (<TCRAFT_ENVELOPE><TCRAFTMESSAGE><LEDGER>) and import non-duplicate ledgers from XML.",
            ],
        },
        HelpEntry {
            category: HelpCategory::Features,
            title: "Vouchers, Modes (Ctrl+H) & Bill-by-Bill Allocation",
            subtitle: "Full double-entry voucher suite with Item, Accounting, and As-Voucher modes.",
            steps: &[
                "• Core Vouchers: F4 Contra, F5 Payment, F6 Receipt, F7 Journal, F8 Sales, F9 Purchase, Alt+F5 Debit Note, Alt+F6 Credit Note, F10 Other Vouchers.",
                "• Voucher Toggles: Ctrl+H cycles Item Invoice / Accounting Invoice / As Voucher; Ctrl+T toggles Post-Dated; Ctrl+L toggles Optional.",
                "• Bill-wise Allocation: Track New Ref (new invoice), Agst Ref (settlement against invoice), Advance, and On Account with automatic aging in Alt+O.",
                "• Press Ctrl+A at any time on the Voucher Entry screen to validate double-entry (Dr = Cr) and save.",
            ],
        },
        HelpEntry {
            category: HelpCategory::Features,
            title: "Invoice Preview, 6 PDF Templates & NPCI UPI QR",
            subtitle: "Professional tax invoices with embedded dynamic UPI payment QR codes.",
            steps: &[
                "• Choose from 6 templates: Classic Tax Invoice, Modern Minimal, Compact POS Receipt, Detailed GST & e-Invoice, Tcraft Goods (Blue & Cream), and Tcraft Services (Blue & Cream).",
                "• Configure your company Bank Account & UPI VPA under Company Settings (Alt+K) -> Bank Accounts & UPI QR to auto-embed payable QR codes on invoices.",
                "• Import supplier PDF invoices directly into draft Journal vouchers via Vouchers & PDF -> Import PDF Invoice.",
            ],
        },
        HelpEntry {
            category: HelpCategory::Features,
            title: "Ratio Analysis (25 Ratios) & Interactive Visual Analytics (Alt+V)",
            subtitle: "Complete Liquidity, Solvency, Profitability & Efficiency ratios plus interactive charts.",
            steps: &[
                "• Ratio Analysis (Alt+R): Computes all 25 standard ratios (Current, Quick, Cash, Debt/Equity, Debt/Assets, Proprietary %, GP %, EBIT %, NP %, ROI %, ROA %, ROCE %, Stock/Debtors/Creditors Turnover & Days, Cash Conversion Cycle, Asset Turnovers).",
                "• Interactive Charts (Alt+V): Filter by category, adjust chart height, sort bars High->Low or Low->High, hover any bar/segment for exact values & percentages, and click to pin/unpin.",
            ],
        },
        HelpEntry {
            category: HelpCategory::Features,
            title: "Theme & Rearrangeable Layout Studio (Company Settings -> Tab 6)",
            subtitle: "5 built-in accounting themes with Light & Dark modes and rearrangeable UI panels.",
            steps: &[
                "• Switch between TCraft Classic, Frappe Books, TCraft-Z, TCraft-Q, and TCraft-O (each with Light and Dark variants) from the Top Bar 🎨 menu or Theme Studio.",
                "• Rearrange Top Menu Bar (Top/Bottom), Shortcuts Bar (Left/Right/Top/Hidden), Status Bar (Bottom/Top/Hidden), Gateway section order, KPI tile order/visibility, and menu columns.",
                "• Customize colors, corner radius, compact spacing, and font scale — all persisted automatically in SQLite.",
            ],
        },
        HelpEntry {
            category: HelpCategory::Workflows,
            title: "Procedure 1: Company Setup & Opening Balances",
            subtitle: "Step-by-step onboarding for a new Indian entity.",
            steps: &[
                "1. Create or select a company (F3 to switch; Top Bar -> Company -> Create New Company). Set State, GST State Code (e.g. 27 Maharashtra, 29 Karnataka), Financial Year Start, and GSTIN.",
                "2. Open F11 Features (Company Settings -> Tab 1) to enable GST, e-Invoice, e-Way Bill, Bill-wise Entry, Inventory, and Payroll.",
                "3. Add Bank Accounts & UPI IDs (Tab 3) and configure GST/Banking Websites (Tab 5).",
                "4. Enter Opening Balances on Ledgers & Stock Items under Masters (Alt+M) and verify Opening Dr = Opening Cr in Trial Balance (Alt+T).",
            ],
        },
        HelpEntry {
            category: HelpCategory::Workflows,
            title: "Procedure 2: Sales-to-Receipt & Purchase-to-Payment Cycle",
            subtitle: "End-to-end GST invoicing, bill settlement, and bank reconciliation.",
            steps: &[
                "1. Press F8 (Sales): Select Customer ledger, add Stock Items (HSN, Qty, Rate). TCraft auto-computes CGST+SGST (intra-state) or IGST (inter-state) from State Codes.",
                "2. Attach a 'New Ref' bill allocation for the invoice amount and press Ctrl+A to save.",
                "3. Press F6 (Receipt): Select Bank/Cash ledger and Customer ledger, link 'Agst Ref' to the pending invoice to clear its outstanding balance.",
                "4. Open Banking & BRS: Import your bank CSV statement and click F8: Auto-Reconcile (or reconcile manually) to match Cash Book with Pass Book.",
            ],
        },
        HelpEntry {
            category: HelpCategory::IndAsProcedures,
            title: "Ind AS 1: Presentation of Financial Statements (Schedule III)",
            subtitle: "Double-entry conservation, Current vs Non-Current classification, and Balance Sheet.",
            steps: &[
                "• Accounting Equation: TCraft enforces Total Assets = Total Liabilities + Capital/Equity + Net Profit on every transaction.",
                "• Balance Sheet (Alt+B): Toggle between Horizontal T-Format and Vertical Schedule III Format (Equity & Liabilities vs Non-Current & Current Assets).",
                "• Profit & Loss A/c (Alt+P): Separates Trading Account (Opening Stock + Purchases + Direct Expenses vs Sales + Closing Stock = Gross Profit) from Income Statement (Indirect Incomes/Expenses = Net Profit).",
                "• Trial Balance (Alt+T): Verifies Opening Dr/Cr, Period Dr/Cr, and Closing Dr/Cr equality across all ledgers.",
            ],
        },
        HelpEntry {
            category: HelpCategory::IndAsProcedures,
            title: "Ind AS 2: Inventories (Weighted Average Valuation)",
            subtitle: "Cost measurement, inventory movement, and COGS reconciliation.",
            steps: &[
                "• Valuation Method: TCraft computes Closing Stock using Weighted Average Cost across Opening Stock + Purchases/Receipt Notes/Credit Notes minus Sales/Delivery Notes/Debit Notes.",
                "• Tax Exclusion: Recoverable GST (Input Tax Credit) is posted to GST Input ledgers and excluded from inventory cost in accordance with Ind AS 2.",
                "• Verify item-wise Opening Qty, Inward, Outward, Closing Qty, Avg Rate, and Closing Value in Stock Summary.",
            ],
        },
        HelpEntry {
            category: HelpCategory::IndAsProcedures,
            title: "Ind AS 7: Statement of Cash Flows & ICAI Bank Reconciliation (BRS)",
            subtitle: "Cash & Cash Equivalents tracking and Cash Book vs Pass Book reconciliation.",
            steps: &[
                "• Cash & Bank Flows: Contra (F4), Payment (F5), and Receipt (F6) vouchers track cash and bank movements; Monthly Trends charts visualize turnover vs purchases.",
                "• ICAI BRS Formula: Balance as per Books + Unpresented Cheques (Payments not cleared) - Uncredited Deposits (Receipts not cleared) = Balance as per Bank Statement.",
                "• Spot Vouchers: Bank charges or interest found in CSV statements can be posted directly as spot Payment/Receipt vouchers and reconciled in one click.",
            ],
        },
        HelpEntry {
            category: HelpCategory::IndAsProcedures,
            title: "Ind AS 109: Financial Instruments — Receivables, Payables & Aging",
            subtitle: "Bill-wise recognition and overdue aging buckets for ECL assessment.",
            steps: &[
                "• Open Bill-wise Outstanding & Aging (Alt+O) to inspect pending Receivables and Payables by due date.",
                "• Aging Buckets: Bills are grouped into Not Due, 0–30 days, 31–60 days, 61–90 days, and >90 days overdue to support Ind AS 109 Expected Credit Loss (ECL) provisioning.",
                "• Partition Conservation: Pending bills + Settled/Agst Ref allocations always reconcile to the party ledger balance.",
            ],
        },
        HelpEntry {
            category: HelpCategory::IndAsProcedures,
            title: "Ind AS 115: Revenue Recognition & Ind AS 19: Employee Benefits",
            subtitle: "Point-in-time GST revenue accounting and monthly payroll accruals.",
            steps: &[
                "• Ind AS 115 (Revenue): Sales (F8) recognize revenue net of GST and Credit Notes (Alt+F6) at transaction value, classified by HSN/SAC and Place of Supply.",
                "• Ind AS 19 (Payroll): Manage employees with Basic, HRA, and Conveyance; TCraft computes statutory PF, ESIC, Professional Tax (PT), and TDS deductions.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Tax Audit (Form 3CD): Sec 40A(3), Sec 43B(h) & MCA Rule 11(g)",
            subtitle: "How Chartered Accountants verify statutory disallowances and audit trails in TCraft.",
            steps: &[
                "• Sec 40A(3) Cash Payments > ₹10,000: Open Audit Prep (Go To -> Yearly / Quarterly Audit Prep), choose FY/Quarter, and run the audit check — TCraft automatically flags every cash Payment voucher exceeding ₹10,000.",
                "• Sec 43B(h) MSME Overdue Payables: Open Bill-wise Outstanding (Alt+O) -> Payables Aging to inspect bills in 31–60, 61–90, and >90 day buckets before year-end finalization.",
                "• MCA Rule 11(g) Audit Trail: Open Edit Log (Alt+E) to inspect immutable Create/Alter/Delete/Cancel logs filtered by voucher, user, or date range.",
                "• Working Papers Export: Click Export Audit Working Papers (PDF) or Export Audit to Excel (.xlsx) directly from Audit Prep for client audit files.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Statutory Audit: Schedule III Final Accounts, SA 520 Ratios & Scrutiny",
            subtitle: "Trial Balance verification, Analytical Procedures (SA 520), and Group Consolidation.",
            steps: &[
                "• Trial Balance & Ledger Scrutiny: Open Trial Balance (Alt+T) to verify Opening Dr=Cr and Closing Dr=Cr, then click any ledger in Masters (Alt+M) or press Alt+S for full Ledger Statement with running balances.",
                "• Schedule III Financial Statements: Open Balance Sheet (Alt+B) and toggle Vertical Schedule III Format; review Trading & P&L (Alt+P) for Gross Profit and Net Profit.",
                "• Analytical Procedures (SA 520): Open Ratio Analysis (Alt+R) to review all 25 Liquidity, Solvency, Profitability, and Turnover ratios + Cash Conversion Cycle, and use Interactive Charts (Alt+V) to spot anomalies.",
                "• Multi-Entity Consolidation: Use Group Company Consolidation (from Gateway/Ratio Analysis) to review consolidated figures across client group companies.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA GST Audit & Reconciliation: GSTR-1, GSTR-3B, HSN & IMS",
            subtitle: "Reconciling books with GST portals, checking incomplete vouchers, and ITC verification.",
            steps: &[
                "• Period Filtering & Exception Check: Open GST Reports, enter YYYY-MM (e.g. 2026-11), and check 'Incomplete / Mismatched Vouchers' for missing party GSTINs or HSN codes.",
                "• GSTR-1 vs GSTR-3B: Cross-check B2B, B2CL, B2CS, CDNR, and HSN-wise totals against 3.1 Outward Tax, 4 Eligible ITC, and 6.1 Net Tax Payable; export GSTR1_export.json.",
                "• Direct Portal Access & IMS: Configure client GST Portal, e-Invoice (IRP), e-Way Bill, and IMS API in Company Settings -> Banking & GST Websites, then Queue & Sync Sales invoices to IMS.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Practice Workflow: ICAI BRS, Client Data Portability & Encryption",
            subtitle: "Bank statement reconciliation, JSON/XML exchange, and encrypted client archives.",
            steps: &[
                "• ICAI Bank Reconciliation: In Banking & BRS, select the client Bank Ledger, paste/import CSV bank statements, run F8: Auto-Reconcile, post Spot Vouchers for bank charges/interest, and export the ICAI-standard BRS PDF.",
                "• Client Data Exchange: Use Company Settings -> Identity & Dates to Export/Import Full Database (JSON), Backup/Restore single companies, or seal archives as AES-256-GCM encrypted .tcbak files.",
                "• TCraft XML Masters: Export/Import client Chart of Accounts ledgers using native TCraft XML (<TCRAFT_ENVELOPE>) under Masters (Alt+M).",
            ],
        },
        HelpEntry {
            category: HelpCategory::ComplianceAndApi,
            title: "Indian GST Compliance (GSTR-1, GSTR-3B, HSN & IMS Sync)",
            subtitle: "GSTIN validation, tax computation, JSON export, and resilient IMS queue.",
            steps: &[
                "• GSTR-1: Categorizes outward supplies into B2B, B2CL (>₹2.5L inter-state unregistered), B2CS, and CDNR, plus HSN-wise summary and JSON export.",
                "• GSTR-3B: Computes 3.1 Outward Tax, 4 Eligible ITC from Purchases, and 6.1 Net Tax Payable (IGST, CGST, SGST, Cess).",
                "• GST/IMS Queue & Websites: Configure GST Portal, e-Invoice (IRP), e-Way Bill, and IMS API URLs in Company Settings -> Banking & GST Websites; queue & sync Sales invoices with automatic retry/backoff.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Tax Audit (Form 3CD): Sec 40A(3), Sec 43B(h) & MCA Rule 11(g)",
            subtitle: "How Chartered Accountants verify statutory disallowances and audit trails in TCraft.",
            steps: &[
                "• Sec 40A(3) Cash Payments > ₹10,000: Open Audit Prep (Go To -> Yearly / Quarterly Audit Prep), choose FY/Quarter, and run the audit check — TCraft automatically flags every cash Payment voucher exceeding ₹10,000.",
                "• Sec 43B(h) MSME Overdue Payables: Open Bill-wise Outstanding (Alt+O) -> Payables Aging to inspect bills in 31–60, 61–90, and >90 day buckets before year-end finalization.",
                "• MCA Rule 11(g) Audit Trail: Open Edit Log (Alt+E) to inspect immutable Create/Alter/Delete/Cancel logs filtered by voucher, user, or date range.",
                "• Working Papers Export: Click Export Audit Working Papers (PDF) or Export Audit to Excel (.xlsx) directly from Audit Prep for client audit files.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Statutory Audit: Schedule III Final Accounts, SA 520 Ratios & Scrutiny",
            subtitle: "Trial Balance verification, Analytical Procedures (SA 520), and Group Consolidation.",
            steps: &[
                "• Trial Balance & Ledger Scrutiny: Open Trial Balance (Alt+T) to verify Opening Dr=Cr and Closing Dr=Cr, then click any ledger in Masters (Alt+M) or press Alt+S for full Ledger Statement with running balances.",
                "• Schedule III Financial Statements: Open Balance Sheet (Alt+B) and toggle Vertical Schedule III Format; review Trading & P&L (Alt+P) for Gross Profit and Net Profit.",
                "• Analytical Procedures (SA 520): Open Ratio Analysis (Alt+R) to review all 25 Liquidity, Solvency, Profitability, and Turnover ratios + Cash Conversion Cycle, and use Interactive Charts (Alt+V) to spot anomalies.",
                "• Multi-Entity Consolidation: Use Group Company Consolidation (from Gateway/Ratio Analysis) to review consolidated figures across client group companies.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA GST Audit & Reconciliation: GSTR-1, GSTR-3B, HSN & IMS",
            subtitle: "Reconciling books with GST portals, checking incomplete vouchers, and ITC verification.",
            steps: &[
                "• Period Filtering & Exception Check: Open GST Reports, enter YYYY-MM (e.g. 2026-11), and check 'Incomplete / Mismatched Vouchers' for missing party GSTINs or HSN codes.",
                "• GSTR-1 vs GSTR-3B: Cross-check B2B, B2CL, B2CS, CDNR, and HSN-wise totals against 3.1 Outward Tax, 4 Eligible ITC, and 6.1 Net Tax Payable; export GSTR1_export.json.",
                "• Direct Portal Access & IMS: Configure client GST Portal, e-Invoice (IRP), e-Way Bill, and IMS API in Company Settings -> Banking & GST Websites, then Queue & Sync Sales invoices to IMS.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Practice Workflow: ICAI BRS, Client Data Portability & Encryption",
            subtitle: "Bank statement reconciliation, JSON/XML exchange, and encrypted client archives.",
            steps: &[
                "• ICAI Bank Reconciliation: In Banking & BRS, select the client Bank Ledger, paste/import CSV bank statements, run F8: Auto-Reconcile, post Spot Vouchers for bank charges/interest, and export the ICAI-standard BRS PDF.",
                "• Client Data Exchange: Use Company Settings -> Identity & Dates to Export/Import Full Database (JSON), Backup/Restore single companies, or seal archives as AES-256-GCM encrypted .tcbak files.",
                "• TCraft XML Masters: Export/Import client Chart of Accounts ledgers using native TCraft XML (<TCRAFT_ENVELOPE>) under Masters (Alt+M).",
            ],
        },
        HelpEntry {
            category: HelpCategory::ComplianceAndApi,
            title: "MCA Rule 11(g) Edit Log, Sec 40A(3) Audit & Encrypted Backups",
            subtitle: "Audit trail, Ind AS audit checks, SQLite storage, and .tcbak sealed backups.",
            steps: &[
                "• MCA Audit Trail (Alt+E): Logs every Create, Alter, Delete, and Cancel action with timestamp, user, and summary; searchable by text and date range.",
                "• Ind AS Audit Prep: Runs automated checks (Trial Balance equality, Sec 40A(3) cash payments > ₹10,000, GSTIN/HSN completeness, Edit Log status) and exports Audit Working Papers (PDF & Excel).",
                "• SQLite & Sealed Backups: All data persists in tcraft.db with pausable chunked migration, full JSON export/import, and AES-256-GCM + Gzip (.tcbak) encrypted backups.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Tax Audit (Form 3CD): Sec 40A(3), Sec 43B(h) & MCA Rule 11(g)",
            subtitle: "How Chartered Accountants verify statutory disallowances and audit trails in TCraft.",
            steps: &[
                "• Sec 40A(3) Cash Payments > ₹10,000: Open Audit Prep (Go To -> Yearly / Quarterly Audit Prep), choose FY/Quarter, and run the audit check — TCraft automatically flags every cash Payment voucher exceeding ₹10,000.",
                "• Sec 43B(h) MSME Overdue Payables: Open Bill-wise Outstanding (Alt+O) -> Payables Aging to inspect bills in 31–60, 61–90, and >90 day buckets before year-end finalization.",
                "• MCA Rule 11(g) Audit Trail: Open Edit Log (Alt+E) to inspect immutable Create/Alter/Delete/Cancel logs filtered by voucher, user, or date range.",
                "• Working Papers Export: Click Export Audit Working Papers (PDF) or Export Audit to Excel (.xlsx) directly from Audit Prep for client audit files.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Statutory Audit: Schedule III Final Accounts, SA 520 Ratios & Scrutiny",
            subtitle: "Trial Balance verification, Analytical Procedures (SA 520), and Group Consolidation.",
            steps: &[
                "• Trial Balance & Ledger Scrutiny: Open Trial Balance (Alt+T) to verify Opening Dr=Cr and Closing Dr=Cr, then click any ledger in Masters (Alt+M) or press Alt+S for full Ledger Statement with running balances.",
                "• Schedule III Financial Statements: Open Balance Sheet (Alt+B) and toggle Vertical Schedule III Format; review Trading & P&L (Alt+P) for Gross Profit and Net Profit.",
                "• Analytical Procedures (SA 520): Open Ratio Analysis (Alt+R) to review all 25 Liquidity, Solvency, Profitability, and Turnover ratios + Cash Conversion Cycle, and use Interactive Charts (Alt+V) to spot anomalies.",
                "• Multi-Entity Consolidation: Use Group Company Consolidation (from Gateway/Ratio Analysis) to review consolidated figures across client group companies.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA GST Audit & Reconciliation: GSTR-1, GSTR-3B, HSN & IMS",
            subtitle: "Reconciling books with GST portals, checking incomplete vouchers, and ITC verification.",
            steps: &[
                "• Period Filtering & Exception Check: Open GST Reports, enter YYYY-MM (e.g. 2026-11), and check 'Incomplete / Mismatched Vouchers' for missing party GSTINs or HSN codes.",
                "• GSTR-1 vs GSTR-3B: Cross-check B2B, B2CL, B2CS, CDNR, and HSN-wise totals against 3.1 Outward Tax, 4 Eligible ITC, and 6.1 Net Tax Payable; export GSTR1_export.json.",
                "• Direct Portal Access & IMS: Configure client GST Portal, e-Invoice (IRP), e-Way Bill, and IMS API in Company Settings -> Banking & GST Websites, then Queue & Sync Sales invoices to IMS.",
            ],
        },
        HelpEntry {
            category: HelpCategory::CaPractice,
            title: "CA Practice Workflow: ICAI BRS, Client Data Portability & Encryption",
            subtitle: "Bank statement reconciliation, JSON/XML exchange, and encrypted client archives.",
            steps: &[
                "• ICAI Bank Reconciliation: In Banking & BRS, select the client Bank Ledger, paste/import CSV bank statements, run F8: Auto-Reconcile, post Spot Vouchers for bank charges/interest, and export the ICAI-standard BRS PDF.",
                "• Client Data Exchange: Use Company Settings -> Identity & Dates to Export/Import Full Database (JSON), Backup/Restore single companies, or seal archives as AES-256-GCM encrypted .tcbak files.",
                "• TCraft XML Masters: Export/Import client Chart of Accounts ledgers using native TCraft XML (<TCRAFT_ENVELOPE>) under Masters (Alt+M).",
            ],
        },
        HelpEntry {
            category: HelpCategory::ComplianceAndApi,
            title: "Axum JSON API, PrimeBanking Webhooks & Built-in MCP Server",
            subtitle: "REST API, async bank webhooks, and AI assistant integration.",
            steps: &[
                "• Axum JSON API & Webhooks: Start/Stop from Company Settings (Tab 0 or Tab 5) or Top Bar. Exposes /health, /api/v1/ledgers, /api/v1/vouchers, /api/v1/reports/financials, and POST /api/v1/webhooks/bank (HMAC-SHA256 + tokio::sync::mpsc auto-reconciliation).",
                "• Built-in MCP Server: Start/Stop the HTTP MCP server (:8788/mcp) from AI / MCP Setup or run 'tcraft --mcp' for stdio JSON-RPC 2.0 with 11 AI tools (including start_webhook_server and stop_webhook_server).",
            ],
        },
    ]
}

pub fn draw_help_guide_screen(
    ui: &mut Ui,
    category: &mut HelpCategory,
    search_query: &mut String,
    card_bg: Color32,
    primary_col: Color32,
    muted_col: Color32,
) {
    ui.heading("TCraft Help Center & Indian Accounting Standards (Ind AS) Guide");
    ui.label(
        RichText::new("Complete reference for TCraft features, accounting workflows, Ind AS procedures, GST compliance, and shortcuts (Press F1 anytime).")
            .color(muted_col),
    );
    ui.separator();

    ui.horizontal_wrapped(|ui| {
        ui.label("Search Help:");
        ui.add(
            egui::TextEdit::singleline(search_query)
                .hint_text("Search feature, Ind AS, GST, BRS, MCP, shortcut...")
                .desired_width(280.0),
        );
        if !search_query.is_empty() && ui.small_button("✖ Clear").clicked() {
            search_query.clear();
        }
        ui.separator();
        for cat in HelpCategory::all() {
            ui.selectable_value(category, *cat, cat.label());
        }
    });
    ui.add_space(8.0);

    let q = search_query.trim().to_lowercase();
    let mut shown = 0usize;
    for entry in all_help_entries() {
        if *category != HelpCategory::All && entry.category != *category {
            continue;
        }
        if !q.is_empty() {
            let hay = format!(
                "{} {} {}",
                entry.title.to_lowercase(),
                entry.subtitle.to_lowercase(),
                entry.steps.join(" ").to_lowercase()
            );
            if !hay.contains(&q) {
                continue;
            }
        }
        shown += 1;
        egui::Frame::group(ui.style())
            .fill(card_bg)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(entry.title).strong().size(14.5).color(primary_col));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(entry.category.label()).small().color(muted_col));
                    });
                });
                ui.label(RichText::new(entry.subtitle).small().italics().color(muted_col));
                ui.add_space(4.0);
                for line in entry.steps {
                    ui.label(*line);
                }
            });
        ui.add_space(6.0);
    }

    if shown == 0 {
        ui.label(RichText::new("No help topics match your filter.").color(muted_col));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_help_entries_cover_features_and_ind_as_procedures() {
        let entries = all_help_entries();
        assert!(entries.len() >= 15);
        assert!(entries.iter().any(|e| e.title.contains("Ind AS 1")));
        assert!(entries.iter().any(|e| e.title.contains("Ind AS 2")));
        assert!(entries.iter().any(|e| e.title.contains("Ind AS 7")));
        assert!(entries.iter().any(|e| e.title.contains("Ind AS 109")));
        assert!(entries.iter().any(|e| e.title.contains("Ind AS 115")));
        assert!(entries.iter().any(|e| e.category == HelpCategory::CaPractice));
        assert!(entries.iter().any(|e| e.title.contains("Form 3CD")));
        assert!(entries.iter().any(|e| e.title.contains("Indian GST Compliance")));
        assert!(entries.iter().any(|e| e.title.contains("MCP Server")));
    }
}
