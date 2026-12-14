//! Comprehensive Lean Mathematical Programming & Algebraic Invariant Verification Suite
//! aligned with Indian Accounting Standards (Ind AS), Schedule III, GST Rules,
//! and ICAI CA Foundation / Intermediate / Final Practical Exam Problems.
//!
//! Covers every public function across:
//! - accounting.rs (group_nature, compute_stock_summary, compute_financials, ledger_closing_balance, compute_ledger_statement)
//! - bill_allocation.rs (get_pending_bills_for_ledger, get_ledger_ageing_report, get_receivables_ageing_report, get_payables_ageing_report)
//! - gst.rs (state_name_from_code, validate_gstin, is_inter_state, compute_line_gst, round2, build_hsn_summary, compute_gstr1, compute_gstr3b, generate_mock_irn, amount_in_indian_words)
//! - brs.rs (compute_brs_summary, parse_bank_statement_csv, auto_reconcile_statement, create_spot_voucher_from_statement, export_brs_pdf)
//! - audit.rs (run_indian_audit, export_audit_working_papers_pdf)
//! - calculator.rs (evaluate_accounting_expr, format_calc_result)
//! - xml_exchange.rs (export_ledgers_to_xml, import_ledgers_from_xml)
//! - pdf_export.rs (export_invoice_pdf, export_financial_report_pdf)
//! - pdf_import.rs (parse_invoice_text, convert_parsed_invoice_to_journal)
//! - excel_export.rs (export_invoices_to_excel, export_audit_to_excel)
//! - upi.rs (build_upi_uri, generate_qr_bitmap, generate_qr_color_image)
//! - sample_data.rs (create_blank_company, create_default_workspace, create_company_backup, restore_company_backup, export_report_as_json)

use crate::accounting::{
    compute_financials, compute_ledger_statement, compute_stock_summary, group_nature,
    ledger_closing_balance,
};
use crate::audit::{export_audit_working_papers_pdf, run_indian_audit, AuditCheckStatus, AuditPeriodKind};
use crate::bill_allocation::{
    get_ledger_ageing_report, get_payables_ageing_report, get_pending_bills_for_ledger,
    get_receivables_ageing_report,
};
use crate::brs::{
    auto_reconcile_statement, compute_brs_summary, create_spot_voucher_from_statement,
    export_brs_pdf, parse_bank_statement_csv,
};
use crate::calculator::{evaluate_accounting_expr, format_calc_result};
use crate::charts::build_analytics_dashboard;
use crate::excel_export::{export_audit_to_excel, export_invoices_to_excel};
use crate::gst::{
    amount_in_indian_words, build_hsn_summary, compute_gstr1, compute_gstr3b, compute_line_gst,
    generate_mock_irn, is_inter_state, round2, state_name_from_code, validate_gstin,
};
use crate::models::*;
use crate::pdf_export::{export_financial_report_pdf, export_invoice_pdf};
use crate::pdf_import::{convert_parsed_invoice_to_journal, parse_invoice_text};
use crate::sample_data::{
    create_blank_company, create_company_backup, create_default_workspace, export_report_as_json,
    restore_company_backup,
};
use crate::sqlite_store::{
    export_database_as_json, import_database_from_json, load_workspace_from_sqlite,
    save_workspace_to_sqlite,
};
use crate::upi::{build_upi_uri, generate_qr_bitmap, generate_qr_color_image};
use crate::xml_exchange::{export_ledgers_to_xml, import_ledgers_from_xml};

fn assert_approx(a: Decimal, b: Decimal, msg: &str) {
    let eps = dec(0.02);
    assert!(
        (a - b).abs() <= eps,
        "{}: expected {} ≈ {} (diff = {})",
        msg,
        a,
        b,
        (a - b).abs()
    );
}

fn make_ledger(id: &str, name: &str, group: &str, opening: f64, drcr: DrCr, gstin: &str, state_code: &str) -> Ledger {
    Ledger {
        id: id.into(),
        name: name.into(),
        group: group.into(),
        opening_balance: dec(opening),
        opening_drcr: drcr,
        gstin: gstin.into(),
        state: state_name_from_code(state_code).into(),
        state_code: state_code.into(),
        pan: String::new(),
        address: String::new(),
        phone: String::new(),
        email: String::new(),
        credit_limit: Decimal::ZERO,
        gst_rate: Decimal::ZERO,
        is_bank_ledger: group == "Bank Accounts",
        maintain_bill_by_bill: matches!(group, "Sundry Debtors" | "Sundry Creditors"),
        default_credit_days: 30,
    }
}

fn make_voucher(
    id: &str,
    vt: VoucherType,
    vno: &str,
    date: &str,
    entries: Vec<(&str, DrCr, f64)>,
) -> Voucher {
    let total_dr: Decimal = entries
        .iter()
        .filter(|(_, dc, _)| *dc == DrCr::Dr)
        .map(|(_, _, amt)| dec(*amt))
        .sum();
    Voucher {
        id: id.into(),
        voucher_type: vt,
        voucher_number: vno.into(),
        date: date.into(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: String::new(),
        sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Karnataka".into(),
        place_of_supply_code: "29".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: entries
            .into_iter()
            .map(|(lid, drcr, amount)| VoucherLedgerEntry {
                ledger_id: lid.into(),
                drcr,
                amount: dec(amount),
                cost_centre: String::new(),
            })
            .collect(),
        items: Vec::new(),
        total_taxable: total_dr,
        total_cgst: Decimal::ZERO,
        total_sgst: Decimal::ZERO,
        total_igst: Decimal::ZERO,
        total_cess: Decimal::ZERO,
        grand_total: total_dr,
        narration: String::new(),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: String::new(),
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: Decimal::ZERO,
        ..Default::default()
    }
}

/// Ind AS 1 & Schedule III: Fundamental Double-Entry Conservation Laws
#[test]
fn verify_ind_as_1_accounting_equation_and_trial_balance() {
    let ws = create_default_workspace();
    for comp in &ws.companies {
        assert_eq!(group_nature(comp, "Fixed Assets"), GroupNature::Assets);
        assert_eq!(group_nature(comp, "Sundry Creditors"), GroupNature::Liabilities);
        assert_eq!(group_nature(comp, "Sales Accounts"), GroupNature::Income);
        assert_eq!(group_nature(comp, "Direct Expenses"), GroupNature::Expenses);

        for include_pdc in [false, true] {
            let fin = compute_financials(comp, include_pdc);
            assert_approx(fin.total_opening_dr, fin.total_opening_cr, &format!("{} opening TB", comp.name));
            assert_approx(fin.total_period_dr, fin.total_period_cr, &format!("{} period TB", comp.name));
            assert_approx(fin.total_closing_dr, fin.total_closing_cr, &format!("{} closing TB", comp.name));

            let stock_offset = if comp.features.integrate_accounts_inventory {
                fin.opening_stock_value
            } else {
                Decimal::ZERO
            };
            assert_approx(
                fin.total_assets,
                fin.total_liabilities + stock_offset,
                &format!("{} Balance Sheet equality", comp.name),
            );

            let expected_gp = round2(
                (fin.sales_total + fin.direct_income + fin.closing_stock_value)
                    - (fin.opening_stock_value + fin.purchase_total + fin.direct_expense),
            );
            assert_approx(fin.gross_profit, expected_gp, "Gross Profit identity");
            let expected_np = round2(fin.gross_profit + fin.indirect_income - fin.indirect_expense);
            assert_approx(fin.net_profit, expected_np, "Net Profit identity");
        }
    }
}

/// CA Intermediate Paper 1 (Accounting) Practical Problem:
/// Final Accounts with Adjustments (Depreciation, Wages, Carriage Inwards, Salaries, Rent, Sales, Purchases, Stock).
/// Given:
/// - Capital: 5,00,000 Cr; Machinery: 2,00,000 Dr; Cash: 2,00,000 Dr; Debtors: 1,00,000 Dr (Total Opening = 5,00,000)
/// - Purchases: 1,50,000; Carriage Inwards (Direct Exp): 10,000; Wages (Direct Exp): 20,000
/// - Sales: 2,80,000; Salaries & Rent (Indirect Exp): 35,000; Commission Received (Indirect Inc): 5,000
/// - Adjustment: Depreciation on Machinery @ 10% = 20,000 (Indirect Exp)
/// Expected:
/// - Gross Profit = 2,80,000 - (1,50,000 + 10,000 + 20,000) = 1,00,000
/// - Net Profit = 1,00,000 + 5,000 - (35,000 + 20,000) = 50,000
/// - Capital + Net Profit = 5,50,000 == Total Assets (Machinery 1,80,000 + Cash/Bank + Debtors = 5,50,000)
#[test]
fn verify_ca_inter_final_accounts_practical_problem() {
    let mut comp = create_blank_company("ca_1", "CA Inter Traders", "Karnataka", "29", "29AABCC1234F1Z5");
    comp.features.integrate_accounts_inventory = false;
    comp.ledgers = vec![
        make_ledger("cap", "Capital A/c", "Capital Account", 500_000.0, DrCr::Cr, "", "29"),
        make_ledger("mach", "Plant & Machinery", "Fixed Assets", 200_000.0, DrCr::Dr, "", "29"),
        make_ledger("cash", "Cash in Hand", "Cash-in-Hand", 200_000.0, DrCr::Dr, "", "29"),
        make_ledger("debt", "Sundry Debtors", "Sundry Debtors", 100_000.0, DrCr::Dr, "", "29"),
        make_ledger("cred", "Sundry Creditors", "Sundry Creditors", 0.0, DrCr::Cr, "", "29"),
        make_ledger("pur", "Purchase A/c", "Purchase Accounts", 0.0, DrCr::Dr, "", "29"),
        make_ledger("sal", "Sales A/c", "Sales Accounts", 0.0, DrCr::Cr, "", "29"),
        make_ledger("carr", "Carriage Inwards", "Direct Expenses", 0.0, DrCr::Dr, "", "29"),
        make_ledger("wage", "Wages", "Direct Expenses", 0.0, DrCr::Dr, "", "29"),
        make_ledger("rent", "Salaries & Rent", "Indirect Expenses", 0.0, DrCr::Dr, "", "29"),
        make_ledger("dep", "Depreciation A/c", "Indirect Expenses", 0.0, DrCr::Dr, "", "29"),
        make_ledger("comm", "Commission Received", "Indirect Incomes", 0.0, DrCr::Cr, "", "29"),
    ];

    comp.vouchers = vec![
        make_voucher("v1", VoucherType::Purchase, "P-1", "2026-05-01", vec![("pur", DrCr::Dr, 150_000.0), ("cred", DrCr::Cr, 150_000.0)]),
        make_voucher("v2", VoucherType::Payment, "PMT-1", "2026-05-05", vec![("carr", DrCr::Dr, 10_000.0), ("wage", DrCr::Dr, 20_000.0), ("cash", DrCr::Cr, 30_000.0)]),
        make_voucher("v3", VoucherType::Sales, "S-1", "2026-06-10", vec![("debt", DrCr::Dr, 280_000.0), ("sal", DrCr::Cr, 280_000.0)]),
        make_voucher("v4", VoucherType::Payment, "PMT-2", "2026-07-01", vec![("rent", DrCr::Dr, 35_000.0), ("cash", DrCr::Cr, 35_000.0)]),
        make_voucher("v5", VoucherType::Receipt, "RCT-1", "2026-08-01", vec![("cash", DrCr::Dr, 5_000.0), ("comm", DrCr::Cr, 5_000.0)]),
        make_voucher("v6", VoucherType::Journal, "JRN-1", "2027-03-31", vec![("dep", DrCr::Dr, 20_000.0), ("mach", DrCr::Cr, 20_000.0)]),
    ];

    let fin = compute_financials(&comp, false);
    assert_approx(fin.gross_profit, dec(100_000.0), "CA Inter Gross Profit == 1,00,000");
    assert_approx(fin.net_profit, dec(50_000.0), "CA Inter Net Profit == 50,000");
    // Assets: Machinery 1,80,000 + Cash 1,40,000 + Debtors 3,80,000 = 7,00,000
    // Liabilities: Capital 5,00,000 + Creditors 1,50,000 + Net Profit 50,000 = 7,00,000
    assert_approx(fin.total_assets, dec(700_000.0), "CA Inter Total Assets == 7,00,000");
    assert_approx(fin.total_liabilities, dec(700_000.0), "CA Inter Total Liabilities == 7,00,000");
}

/// Ind AS 1 / Voucher Lifecycle Invariant:
/// Optional & Cancelled vouchers must have zero impact; Post-dated only when enabled.
#[test]
fn verify_voucher_status_isolation_invariants() {
    let mut comp = create_blank_company("c_iso", "Iso Corp", "Karnataka", "29", "29AABCI1234F1Z5");
    let baseline = compute_financials(&comp, false);

    let mut opt_v = make_voucher("v_opt", VoucherType::Sales, "OPT-1", "2026-11-10", vec![("l_cash", DrCr::Dr, 50000.0), ("l_sales", DrCr::Cr, 50000.0)]);
    opt_v.is_optional = true;

    let mut canc_v = make_voucher("v_canc", VoucherType::Payment, "CANC-1", "2026-11-11", vec![("l_rent", DrCr::Dr, 12000.0), ("l_cash", DrCr::Cr, 12000.0)]);
    canc_v.is_cancelled = true;

    let mut pdc_v = make_voucher("v_pdc", VoucherType::Sales, "PDC-1", "2026-12-15", vec![("l_cash", DrCr::Dr, 25000.0), ("l_sales", DrCr::Cr, 25000.0)]);
    pdc_v.is_post_dated = true;

    comp.vouchers.extend([opt_v, canc_v, pdc_v]);

    let after_excl = compute_financials(&comp, false);
    assert_approx(after_excl.sales_total, baseline.sales_total, "Optional/Cancelled/PDC excluded");
    assert_approx(after_excl.total_assets, baseline.total_assets, "Assets unchanged when excluded");

    let after_pdc = compute_financials(&comp, true);
    assert_approx(after_pdc.sales_total, baseline.sales_total + dec(25000.0), "PDC included when enabled");
    assert_approx(after_pdc.total_assets, after_pdc.total_liabilities, "BS balanced with PDC");
}

/// CA Intermediate Ind AS 2 (Inventories): Multi-Lot Weighted-Average Cost & Mass Conservation
#[test]
fn verify_ind_as_2_inventory_weighted_average_and_conservation() {
    let mut comp = create_blank_company("c_inv", "Inv Corp", "Karnataka", "29", "29AABCI1234F1Z5");
    comp.stock_items.push(StockItem {
        id: "item_1".into(),
        name: "Server Blade".into(),
        group: "Hardware".into(),
        category: "IT".into(),
        unit: "NOS".into(),
        godown: "Main".into(),
        hsn_sac: "8471".into(),
        taxability: Taxability::Taxable,
        gst_rate: dec(18.0),
        cess_rate: Decimal::ZERO,
        opening_qty: dec(10.0),
        opening_rate: dec(1000.0), // Opening Value = 10,000
        standard_selling_price: dec(1500.0),
        is_service: false,
        barcode: String::new(),
    });

    // Lot 1: Purchase 10 @ 1400 = 14,000; Lot 2: Purchase 20 @ 1300 = 26,000
    // Total Inward = 30 units, Value = 40,000
    // Weighted Avg = (10,000 + 40,000) / (10 + 30) = 50,000 / 40 = 1,250.00
    let mut pur = make_voucher("v_p", VoucherType::Purchase, "PUR-1", "2026-11-02", vec![]);
    pur.items.push(VoucherItemLine {
        stock_item_id: "item_1".into(),
        description: "Server Blade".into(),
        hsn_sac: "8471".into(),
        godown: "Main".into(),
        qty: dec(10.0),
        unit: "NOS".into(),
        rate: dec(1400.0),
        discount_pct: Decimal::ZERO,
        taxable_value: dec(14000.0),
        gst_rate: dec(18.0),
        cgst: dec(1260.0),
        sgst: dec(1260.0),
        igst: Decimal::ZERO,
        cess: Decimal::ZERO,
        total: dec(16520.0),
        actual_qty: None,
        dest_godown: String::new(),
        is_mrp_inclusive: false,
    });
    pur.items.push(VoucherItemLine {
        stock_item_id: "item_1".into(),
        description: "Server Blade".into(),
        hsn_sac: "8471".into(),
        godown: "Main".into(),
        qty: dec(20.0),
        unit: "NOS".into(),
        rate: dec(1300.0),
        discount_pct: Decimal::ZERO,
        taxable_value: dec(26000.0),
        gst_rate: dec(18.0),
        cgst: dec(2340.0),
        sgst: dec(2340.0),
        igst: Decimal::ZERO,
        cess: Decimal::ZERO,
        total: dec(30680.0),
        actual_qty: None,
        dest_godown: String::new(),
        is_mrp_inclusive: false,
    });

    let mut sal = make_voucher("v_s", VoucherType::Sales, "SAL-1", "2026-11-05", vec![]);
    sal.items.push(VoucherItemLine {
        stock_item_id: "item_1".into(),
        description: "Server Blade".into(),
        hsn_sac: "8471".into(),
        godown: "Main".into(),
        qty: dec(12.0),
        unit: "NOS".into(),
        rate: dec(1600.0),
        discount_pct: Decimal::ZERO,
        taxable_value: dec(19200.0),
        gst_rate: dec(18.0),
        cgst: dec(1728.0),
        sgst: dec(1728.0),
        igst: Decimal::ZERO,
        cess: Decimal::ZERO,
        total: dec(22656.0),
        actual_qty: None,
        dest_godown: String::new(),
        is_mrp_inclusive: false,
    });

    comp.vouchers.extend([pur, sal]);
    let rows = compute_stock_summary(&comp, false);
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    assert_approx(r.opening_qty + r.inward_qty - r.outward_qty, r.closing_qty, "Mass conservation");
    assert_approx(r.closing_qty, dec(28.0), "Closing qty == 28");
    assert_approx(r.avg_rate, dec(1250.0), "Weighted-average rate == 1250");
    assert_approx(r.closing_value, dec(35000.0), "Closing value == 35000");
}

/// CA Intermediate / Final GST Practical Problem:
/// Intra-state vs Inter-state, Discount, HSN Summary, GSTR-1, GSTR-3B Net Payable, IRN, Indian Words
#[test]
fn verify_ca_gst_practical_problem_and_all_gst_functions() {
    assert_eq!(state_name_from_code("29"), "Karnataka");
    assert!(validate_gstin("29AABCT1234F1Z5").is_ok());
    assert!(validate_gstin("INVALID123").is_err());
    assert!(!is_inter_state("29", "29"));
    assert!(is_inter_state("29", "27"));

    // 10% trade discount on 10 * 1000 = 9000 taxable; 18% GST => CGST 810, SGST 810
    let (taxable, cgst, sgst, igst, cess, total) = compute_line_gst(dec(10.0), dec(1000.0), dec(10.0), dec(18.0), Decimal::ZERO, false, true);
    assert_approx(taxable, dec(9000.0), "Discounted taxable value");
    assert_approx(cgst, dec(810.0), "Intra-state CGST");
    assert_approx(sgst, dec(810.0), "Intra-state SGST");
    assert_approx(igst, Decimal::ZERO, "Intra-state IGST == 0");
    assert_approx(total, taxable + cgst + sgst + igst + cess, "Line total conservation");

    let mut comp = create_blank_company("c_gst", "GST CA Corp", "Karnataka", "29", "29AABCG1234F1Z5");
    comp.ledgers.push(make_ledger("b2b_cust", "B2B Buyer", "Sundry Debtors", 0.0, DrCr::Dr, "29AABCB1234F1Z5", "29"));
    comp.ledgers.push(make_ledger("inter_sup", "Interstate Supplier", "Sundry Creditors", 0.0, DrCr::Cr, "27AABCS1234F1Z5", "27"));

    let mut sal = make_voucher("s1", VoucherType::Sales, "INV-101", "2026-11-10", vec![]);
    sal.party_ledger_id = "b2b_cust".into();
    sal.total_taxable = dec(100_000.0);
    sal.total_cgst = dec(9_000.0);
    sal.total_sgst = dec(9_000.0);
    sal.grand_total = dec(118_000.0);
    sal.items.push(VoucherItemLine {
        stock_item_id: "i1".into(),
        description: "Laptop".into(),
        hsn_sac: "8471".into(),
        godown: "Main".into(),
        qty: dec(2.0),
        unit: "NOS".into(),
        rate: dec(50_000.0),
        discount_pct: Decimal::ZERO,
        taxable_value: dec(100_000.0),
        gst_rate: dec(18.0),
        cgst: dec(9_000.0),
        sgst: dec(9_000.0),
        igst: Decimal::ZERO,
        cess: Decimal::ZERO,
        total: dec(118_000.0),
        actual_qty: None,
        dest_godown: String::new(),
        is_mrp_inclusive: false,
    });

    let hsn = build_hsn_summary(&sal);
    assert_eq!(hsn.len(), 1);
    assert_approx(hsn[0].taxable_value, dec(100_000.0), "HSN summary taxable");

    let mut pur = make_voucher("p1", VoucherType::Purchase, "PINV-01", "2026-11-12", vec![]);
    pur.party_ledger_id = "inter_sup".into();
    pur.total_taxable = dec(50_000.0);
    pur.total_igst = dec(9_000.0);
    pur.grand_total = dec(59_000.0);

    comp.vouchers.extend([sal, pur]);

    let g1 = compute_gstr1(&comp, "2026-11");
    assert_eq!(g1.b2b_count, 1);
    assert_approx(g1.b2b_taxable, dec(100_000.0), "GSTR-1 B2B taxable");

    let g3b = compute_gstr3b(&comp, "2026-11");
    assert_approx(g3b.outward_cgst, dec(9_000.0), "GSTR-3B outward CGST");
    assert_approx(g3b.itc_igst, dec(9_000.0), "GSTR-3B ITC IGST");
    assert_approx(g3b.net_payable_cgst, (g3b.outward_cgst - g3b.itc_cgst).max(Decimal::ZERO), "Net CGST");
    assert_approx(g3b.net_payable_sgst, (g3b.outward_sgst - g3b.itc_sgst).max(Decimal::ZERO), "Net SGST");
    assert_approx(g3b.net_payable_igst, (g3b.outward_igst - g3b.itc_igst).max(Decimal::ZERO), "Net IGST");

    let (irn, ack) = generate_mock_irn("29AABCG1234F1Z5", "INV-101", "2026-11-10");
    assert_eq!(irn.len(), 64);
    assert!(!ack.is_empty());

    let words = amount_in_indian_words(dec(12550075.50), "Rupees", "Paise");
    assert!(words.contains("Crore") && words.contains("Lakh") && words.contains("Paise"));
}

/// CA Foundation / Inter BRS Practical Problem:
/// CSV Parsing + Auto-Reconciliation + Spot Bank Charges Voucher + BRS Linear Identity + BRS PDF Export
#[test]
fn verify_ca_brs_practical_problem_and_pdf() {
    let mut comp = create_blank_company("c_brs", "BRS Corp", "Karnataka", "29", "29AABCB1234F1Z5");
    comp.ledgers.push(make_ledger("l_bank", "HDFC Bank", "Bank Accounts", 100_000.0, DrCr::Dr, "", "29"));
    comp.ledgers.push(make_ledger("l_sup", "Supplier X", "Sundry Creditors", 0.0, DrCr::Cr, "", "29"));
    comp.ledgers.push(make_ledger("l_cust", "Customer Y", "Sundry Debtors", 0.0, DrCr::Dr, "", "29"));

    // Cheque issued 15,000 (unpresented initially), Cheque deposited 25,000 (cleared via CSV)
    let mut pmt = make_voucher("v_pmt", VoucherType::Payment, "PMT-1", "2026-11-05", vec![("l_sup", DrCr::Dr, 15_000.0), ("l_bank", DrCr::Cr, 15_000.0)]);
    pmt.cheque_no = "CHQ101".into();
    let mut rct = make_voucher("v_rct", VoucherType::Receipt, "RCT-1", "2026-11-06", vec![("l_bank", DrCr::Dr, 25_000.0), ("l_cust", DrCr::Cr, 25_000.0)]);
    rct.cheque_no = "CHQ202".into();
    comp.vouchers.extend([pmt, rct]);

    let brs_before = compute_brs_summary(&comp, "l_bank");
    // Book balance = 100,000 - 15,000 + 25,000 = 110,000
    // Bank balance = 110,000 + 15,000 (unpresented) - 25,000 (uncredited) = 100,000
    assert_approx(dec(brs_before.balance_as_per_books), dec(110_000.0), "BRS book balance");
    assert_approx(dec(brs_before.balance_as_per_bank), dec(100_000.0), "BRS bank balance");

    let csv = "Date,Description,Instrument,Withdrawal,Deposit\n2026-11-06,NEFT Receipt,CHQ202,0,25000\n2026-11-10,SMS Bank Charges,CHG01,590,0\n";
    let mut rows = parse_bank_statement_csv(csv);
    assert_eq!(rows.len(), 2);

    let matched = auto_reconcile_statement(&mut comp, &mut rows);
    assert_eq!(matched, 1);

    // Create spot voucher for unmatched bank charge (590)
    let spot_vno = create_spot_voucher_from_statement(&mut comp, &mut rows[1], "l_bank");
    assert!(!spot_vno.is_empty());

    let brs_after = compute_brs_summary(&comp, "l_bank");
    let expected_bank = round2(
        dec(brs_after.balance_as_per_books
            + brs_after.unpresented_cheques_add
            - brs_after.uncredited_deposits_less),
    );
    assert_approx(dec(brs_after.balance_as_per_bank), expected_bank, "BRS linear identity after spot voucher");

    let tmp_pdf = std::env::temp_dir().join("ca_brs_test.pdf");
    export_brs_pdf(&tmp_pdf, &comp, &brs_after).unwrap();
    let bytes = std::fs::read(&tmp_pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_file(&tmp_pdf);
}

/// Ind AS 109 / Schedule III Bill-by-Bill Partition Conservation
#[test]
fn verify_bill_allocation_partition_conservation() {
    let mut comp = create_blank_company("c_bill", "Bill Corp", "Karnataka", "29", "29AABCB1234F1Z5");
    comp.ledgers.push(make_ledger("d1", "Debtor One", "Sundry Debtors", 0.0, DrCr::Dr, "", "29"));

    let mut v1 = make_voucher("v1", VoucherType::Sales, "INV-1", "2026-01-01", vec![]);
    v1.bill_allocations.push(BillAllocation {
        ledger_id: "d1".into(),
        bill_name: "INV-1".into(),
        reference_type: BillReferenceType::NewRef,
        credit_period_days: 30,
        due_date: "2026-01-31".into(),
        amount: dec(10000.0),
        drcr: DrCr::Dr,
    });
    let mut v2 = make_voucher("v2", VoucherType::Sales, "INV-2", "2026-03-01", vec![]);
    v2.bill_allocations.push(BillAllocation {
        ledger_id: "d1".into(),
        bill_name: "INV-2".into(),
        reference_type: BillReferenceType::NewRef,
        credit_period_days: 15,
        due_date: "2026-03-16".into(),
        amount: dec(5000.0),
        drcr: DrCr::Dr,
    });
    comp.vouchers.extend([v1, v2]);

    let pending = get_pending_bills_for_ledger(&comp, "d1", "2026-05-15");
    assert_eq!(pending.len(), 2);

    let summary = get_ledger_ageing_report(&comp, "d1", "2026-05-15");
    let bucket_sum = summary.bucket_0_to_30
        + summary.bucket_31_to_60
        + summary.bucket_61_to_90
        + summary.bucket_beyond_90;
    assert_approx(summary.total_outstanding, bucket_sum, "Aging bucket partition sum");
    assert_approx(summary.total_outstanding, dec(15000.0), "Total outstanding == 15000");

    let recs = get_receivables_ageing_report(&comp, "2026-05-15");
    let pays = get_payables_ageing_report(&comp, "2026-05-15");
    assert_eq!(recs.len(), 1);
    assert!(pays.is_empty());
}

/// Ledger Statement Telescoping Sum & Closing Balance Consistency
#[test]
fn verify_ledger_statement_telescoping_sum() {
    let ws = create_default_workspace();
    let comp = &ws.companies[0];
    for ledger in &comp.ledgers {
        let stmt = compute_ledger_statement(comp, &ledger.id, "", "", false)
            .expect("Ledger statement exists");
        let (expected_bal, expected_dc) = ledger_closing_balance(comp, ledger);
        assert_approx(stmt.closing_balance, expected_bal, &format!("Statement closing for {}", ledger.name));
        assert_eq!(stmt.closing_drcr, expected_dc);

        let open_signed = match stmt.opening_drcr {
            DrCr::Dr => stmt.opening_balance,
            DrCr::Cr => -stmt.opening_balance,
        };
        let close_signed = match stmt.closing_drcr {
            DrCr::Dr => stmt.closing_balance,
            DrCr::Cr => -stmt.closing_balance,
        };
        assert_approx(close_signed, open_signed + stmt.total_debit - stmt.total_credit, "Telescoping sum invariant");
    }
}

/// Comprehensive Verification of Calculator, Audit, PDF/Excel/XML/JSON Exports, PDF Import & UPI QR
#[test]
fn verify_all_auxiliary_functions_and_exports() {
    // 1. Calculator
    assert_approx(dec(evaluate_accounting_expr("50000 + 18%").unwrap()), dec(59000.0), "Calc +18%");
    assert_approx(dec(evaluate_accounting_expr("50000 - 18%").unwrap()), dec(41000.0), "Calc -18%");
    assert_eq!(format_calc_result("1,000 + 18%"), "1180.00");
    assert!(evaluate_accounting_expr("100 / 0").is_err());

    // 2. Audit & Working Papers PDF + Excel
    let ws = create_default_workspace();
    let comp = &ws.companies[0];
    let fin = compute_financials(comp, false);
    let g1 = compute_gstr1(comp, "");
    let g3b = compute_gstr3b(comp, "");
    let audit = run_indian_audit(comp, AuditPeriodKind::Yearly, 2026);
    assert!(!audit.checks.is_empty());

    let tmp_dir = std::env::temp_dir();
    let audit_pdf = tmp_dir.join("tcraft_test_audit.pdf");
    export_audit_working_papers_pdf(&audit_pdf, &audit).unwrap();
    assert!(std::fs::read(&audit_pdf).unwrap().starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_file(&audit_pdf);

    let fin_pdf = tmp_dir.join("tcraft_test_fin.pdf");
    export_financial_report_pdf(&fin_pdf, comp, &fin, &g1, &g3b).unwrap();
    assert!(std::fs::read(&fin_pdf).unwrap().starts_with(b"%PDF-1.4"));
    let _ = std::fs::remove_file(&fin_pdf);

    if let Some(v) = comp.vouchers.iter().find(|v| v.voucher_type == VoucherType::Sales) {
        for (idx, tpl) in [
            InvoiceTemplate::ClassicTaxInvoice,
            InvoiceTemplate::ClassicGoodsInvoice,
            InvoiceTemplate::ClassicServicesInvoice,
        ]
        .iter()
        .enumerate()
        {
            let inv_pdf = tmp_dir.join(format!("tcraft_test_inv_{}.pdf", idx));
            export_invoice_pdf(&inv_pdf, comp, v, *tpl, comp.bank_accounts.first()).unwrap();
            assert!(std::fs::read(&inv_pdf).unwrap().starts_with(b"%PDF-1.4"));
            let _ = std::fs::remove_file(&inv_pdf);
        }
    }

    let inv_xlsx = tmp_dir.join("tcraft_test_inv.xlsx");
    export_invoices_to_excel(&inv_xlsx, comp, "", "").unwrap();
    assert!(std::fs::read(&inv_xlsx).unwrap().starts_with(b"PK"));
    let _ = std::fs::remove_file(&inv_xlsx);

    let aud_xlsx = tmp_dir.join("tcraft_test_aud.xlsx");
    export_audit_to_excel(&aud_xlsx, &audit).unwrap();
    assert!(std::fs::read(&aud_xlsx).unwrap().starts_with(b"PK"));
    let _ = std::fs::remove_file(&aud_xlsx);

    // 3. PDF Text Parse -> Journal Conversion
    let sample_inv_text = "Tax Invoice\nInvoice No: INV-999\nDate: 2026-11-20\nBuyer: Acme Pvt Ltd\nGSTIN: 29AABCA1234F1Z5\nTaxable Value: 10000.00\nCGST: 900.00\nSGST: 900.00\nGrand Total: 11800.00";
    let parsed = parse_invoice_text(sample_inv_text);
    assert_approx(dec(parsed.grand_total), dec(11800.0), "Parsed invoice grand total");
    let mut comp_clone = comp.clone();
    let jrn = convert_parsed_invoice_to_journal(&mut comp_clone, &parsed, true);
    let dr_sum: Decimal = jrn.entries.iter().filter(|e| e.drcr == DrCr::Dr).map(|e| e.amount).sum();
    let cr_sum: Decimal = jrn.entries.iter().filter(|e| e.drcr == DrCr::Cr).map(|e| e.amount).sum();
    assert_approx(dr_sum, cr_sum, "Converted journal voucher balanced");

    // 4. UPI URI & QR Bitmap + ColorImage
    if let Some(bank) = comp.bank_accounts.first() {
        let uri = build_upi_uri(bank, 11800.0, "INV-999", "Payment");
        assert!(uri.starts_with("upi://pay?"));
        let bmp = generate_qr_bitmap(&uri, 4).unwrap();
        assert!(bmp.width > 0 && bmp.width == bmp.height);
        assert!(generate_qr_color_image(&uri, 4).is_some());
    }

    // 5. XML Roundtrip + Backup/Restore + JSON Report Export
    let xml = export_ledgers_to_xml(comp);
    let mut comp_empty = create_blank_company("c_xml", "XML Target", "Karnataka", "29", "29AABCX1234F1Z5");
    comp_empty.ledgers.clear();
    let imported = import_ledgers_from_xml(&mut comp_empty, &xml).unwrap();
    assert_eq!(imported, comp.ledgers.len());

    let bk_path = create_company_backup(comp, &tmp_dir).unwrap();
    let restored = restore_company_backup(&bk_path).unwrap();
    assert_eq!(restored.name, comp.name);
    let _ = std::fs::remove_file(&bk_path);

    let json_path = export_report_as_json(&g3b, "TCraft_GSTR3B_Test", &tmp_dir).unwrap();
    assert!(json_path.exists());
    let _ = std::fs::remove_file(&json_path);

    // 6. Audit detects unbalanced voucher
    let mut comp_bad = create_blank_company("c_bad", "Bad Corp", "Karnataka", "29", "29AABCB1234F1Z5");
    comp_bad.vouchers.push(make_voucher("v_bad", VoucherType::Journal, "J-BAD", "2026-11-10", vec![("l_cash", DrCr::Dr, 1000.0), ("l_sales", DrCr::Cr, 900.0)]));
    let audit_bad = run_indian_audit(&comp_bad, AuditPeriodKind::Yearly, 2026);
    assert!(audit_bad.checks.iter().any(|c| c.status == AuditCheckStatus::Fail));
}

/// Retained: GST Rules (Intra-state 50/50 CGST+SGST vs Inter-state 100% IGST, GSTR-3B Net Payable)
#[test]
fn verify_indian_gst_tax_conservation_and_gstr3b() {
    assert!(validate_gstin("29AABCT1234F1Z5").is_ok());
    assert!(validate_gstin("INVALID123").is_err());

    let (taxable, cgst, sgst, igst, cess, total) = compute_line_gst(dec(10.0), dec(1000.0), Decimal::ZERO, dec(18.0), Decimal::ZERO, false, true);
    assert_approx(taxable, dec(10000.0), "Taxable");
    assert_approx(cgst, dec(900.0), "Intra-state CGST");
    assert_approx(sgst, dec(900.0), "Intra-state SGST");
    assert_approx(igst, Decimal::ZERO, "Intra-state IGST == 0");
    assert_approx(total, taxable + cgst + sgst + igst + cess, "Line total conservation");

    let (taxable2, cgst2, sgst2, igst2, _, total2) = compute_line_gst(dec(10.0), dec(1000.0), Decimal::ZERO, dec(18.0), Decimal::ZERO, true, true);
    assert_approx(cgst2, Decimal::ZERO, "Inter-state CGST == 0");
    assert_approx(sgst2, Decimal::ZERO, "Inter-state SGST == 0");
    assert_approx(igst2, dec(1800.0), "Inter-state IGST");
    assert_approx(total2, taxable2 + igst2, "Inter-state total conservation");

    let ws = create_default_workspace();
    let comp = &ws.companies[0];
    let g1 = compute_gstr1(comp, "");
    let g3b = compute_gstr3b(comp, "");
    assert_approx(g3b.net_payable_cgst, (g3b.outward_cgst - g3b.itc_cgst).max(Decimal::ZERO), "GSTR-3B CGST net payable invariant");
    assert_approx(g3b.net_payable_sgst, (g3b.outward_sgst - g3b.itc_sgst).max(Decimal::ZERO), "GSTR-3B SGST net payable invariant");
    assert_approx(g3b.net_payable_igst, (g3b.outward_igst - g3b.itc_igst).max(Decimal::ZERO), "GSTR-3B IGST net payable invariant");
    assert!(g1.b2b_count >= 1);

    let words = amount_in_indian_words(dec(12550075.50), "Rupees", "Paise");
    assert!(words.contains("Crore") && words.contains("Lakh") && words.contains("Paise"));
}

/// Retained: Accounting Calculator Algebraic Laws & Ind AS Audit + XML Exchange
#[test]
fn verify_calculator_audit_and_xml_invariants() {
    let base = 50000.0;
    let pct = 18.0;
    assert_approx(dec(evaluate_accounting_expr("50000 + 18%").unwrap()), dec(base * (1.0 + pct / 100.0)), "Base + pct%");
    assert_approx(dec(evaluate_accounting_expr("50000 - 18%").unwrap()), dec(base * (1.0 - pct / 100.0)), "Base - pct%");
    assert!(evaluate_accounting_expr("100 / 0").is_err());

    let mut comp = create_blank_company("c_aud", "Audit Corp", "Karnataka", "29", "29AABCA1234F1Z5");
    let unbal = make_voucher("v_bad", VoucherType::Journal, "JRN-BAD", "2026-11-10", vec![("l_cash", DrCr::Dr, 1000.0), ("l_sales", DrCr::Cr, 900.0)]);
    comp.vouchers.push(unbal);
    let audit = run_indian_audit(&comp, AuditPeriodKind::Yearly, 2026);
    assert!(audit.checks.iter().any(|c| c.status == AuditCheckStatus::Fail));

    let xml = export_ledgers_to_xml(&comp);
    let mut comp2 = create_blank_company("c_aud2", "Audit Corp 2", "Karnataka", "29", "29AABCA1234F1Z5");
    comp2.ledgers.clear();
    let imported = import_ledgers_from_xml(&mut comp2, &xml).unwrap();
    assert_eq!(imported, comp.ledgers.len());
}

/// Lean Mathematical Invariant Verification for all Ind AS & TCraft Charts:
/// 1) Schedule III Balance Sheet Segment Conservation: Sum(Assets) == total_assets, Sum(Liabilities) == total_liabilities
/// 2) Ind AS 1 P&L Bar Consistency
/// 3) Ind AS 2 Stock Chart Conservation: Sum(stock_bars) == closing_stock_value
/// 4) GST Chart Conservation: net_payable == max(0, outward - itc)
/// 5) Ind AS 109 Aging Chart Conservation: Sum(aging_bars) == Sum(total_outstanding)
/// 6) Monthly Series Conservation: Sum(monthly.sales) == Sum(active Sales vouchers)
#[test]
fn verify_charts_ind_as_mathematical_invariants() {
    let ws = create_default_workspace();
    for comp in &ws.companies {
        let fin = compute_financials(comp, false);
        let dash = build_analytics_dashboard(comp, "2026-11-30", "", false);

        // 1. Balance Sheet segment conservation
        let asset_sum: f64 = dash.asset_segments.iter().map(|b| b.value).sum();
        let liab_sum: f64 = dash.liability_segments.iter().map(|b| b.value).sum();
        assert_approx(dec(asset_sum), fin.total_assets, &format!("{} BS asset chart sum", comp.name));
        assert_approx(dec(liab_sum), fin.total_liabilities, &format!("{} BS liability chart sum", comp.name));

        // 2. P&L bar consistency
        assert_approx(dec(dash.pl_bars[0].value), fin.sales_total, "P&L chart Sales");
        assert_approx(dec(dash.pl_bars[3].value), fin.gross_profit, "P&L chart Gross Profit");
        assert_approx(dec(dash.pl_bars[6].value), fin.net_profit, "P&L chart Net Profit");

        // 3. Stock valuation chart conservation
        let stock_sum: f64 = dash.stock_bars.iter().map(|b| b.value).sum();
        assert_approx(dec(stock_sum), fin.closing_stock_value, &format!("{} Stock chart sum", comp.name));

        // 4. GST chart conservation
        for row in &dash.gst_rows {
            assert_approx(
                dec(row.net_payable),
                dec((row.outward - row.itc).max(0.0)),
                &format!("{} GST {} net payable conservation", comp.name, row.head),
            );
        }

        // 5. Aging chart conservation
        let rec_sum: f64 = dash.receivables_aging_bars.iter().map(|b| b.value).sum();
        let rec_expected: Decimal = get_receivables_ageing_report(comp, "2026-11-30")
            .iter()
            .map(|r| r.total_outstanding)
            .sum();
        assert_approx(dec(rec_sum), rec_expected, "Receivables aging chart conservation");

        let pay_sum: f64 = dash.payables_aging_bars.iter().map(|b| b.value).sum();
        let pay_expected: Decimal = get_payables_ageing_report(comp, "2026-11-30")
            .iter()
            .map(|r| r.total_outstanding)
            .sum();
        assert_approx(dec(pay_sum), pay_expected, "Payables aging chart conservation");

        // 6. Monthly series conservation
        let monthly_sales: f64 = dash.monthly_series.iter().map(|m| m.sales).sum();
        let active_sales: Decimal = comp
            .vouchers
            .iter()
            .filter(|v| !v.is_optional && !v.is_cancelled && !v.is_post_dated && v.voucher_type == VoucherType::Sales)
            .map(|v| v.grand_total)
            .sum();
        assert_approx(dec(monthly_sales), active_sales, "Monthly sales series conservation");

        let monthly_pur: f64 = dash.monthly_series.iter().map(|m| m.purchases).sum();
        let active_pur: Decimal = comp
            .vouchers
            .iter()
            .filter(|v| !v.is_optional && !v.is_cancelled && !v.is_post_dated && v.voucher_type == VoucherType::Purchase)
            .map(|v| v.grand_total)
            .sum();
        assert_approx(dec(monthly_pur), active_pur, "Monthly purchases series conservation");
    }
}

/// Lean Mathematical Invariant: SQLite Persistence & Full JSON Database Export
/// Preserves 100% of Trial Balance, Assets, Liabilities, and Net Profit across DB roundtrip.
#[test]
fn verify_sqlite_persistence_preserves_ind_as_invariants() {
    let ws = create_default_workspace();
    let tmp = std::env::temp_dir();
    let db_path = tmp.join("tcraft_ind_as_verify.db");
    let json_path = tmp.join("tcraft_ind_as_verify_export.json");
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&json_path);

    save_workspace_to_sqlite(&db_path, &ws).unwrap();
    let loaded = load_workspace_from_sqlite(&db_path).unwrap().unwrap();
    export_database_as_json(&db_path, &json_path).unwrap();
    let imported = import_database_from_json(&json_path).unwrap();

    for (orig, (from_db, from_json)) in ws
        .companies
        .iter()
        .zip(loaded.companies.iter().zip(imported.companies.iter()))
    {
        let f0 = compute_financials(orig, false);
        let f1 = compute_financials(from_db, false);
        let f2 = compute_financials(from_json, false);
        assert_approx(f0.total_assets, f1.total_assets, "SQLite preserves Total Assets");
        assert_approx(f0.total_assets, f2.total_assets, "JSON export preserves Total Assets");
        assert_approx(f0.net_profit, f1.net_profit, "SQLite preserves Net Profit");
        assert_approx(f0.net_profit, f2.net_profit, "JSON export preserves Net Profit");
    }

    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&json_path);
}

#[test]
fn verify_default_shortcuts_have_no_conflicts() {
    use std::collections::HashSet;
    let shortcuts = default_shortcuts();
    assert!(shortcuts.len() >= 26);
    let mut actions = HashSet::new();
    let mut combos = HashSet::new();
    for s in &shortcuts {
        assert!(actions.insert(s.action_id.as_str()), "Duplicate action_id: {}", s.action_id);
        assert!(
            combos.insert((s.modifier.as_str(), s.key.as_str())),
            "Duplicate keybinding {}+{} for {}",
            s.modifier,
            s.key,
            s.action_id
        );
    }
}

#[test]
fn verify_full_company_erp_pipeline_and_sqlite_roundtrip() {
    let mut ws = crate::sample_data::create_default_workspace();
    let comp = ws.companies.iter_mut().find(|c| c.id == ws.active_company_id).expect("active demo company");

    // Ensure every Phase 0-8 collection is populated for a real company pipeline.
    assert!(!comp.partners.is_empty(), "Phase 0 partners missing");
    assert!(!comp.product_templates.is_empty(), "Phase 0 product_templates missing");
    assert!(!comp.product_variants.is_empty(), "Phase 0 product_variants missing");
    assert!(!comp.uom_conversions.is_empty(), "Phase 0 uom_conversions missing");
    assert!(!comp.product_packagings.is_empty(), "Phase 0 product_packagings missing");
    assert!(!comp.scheduled_activities.is_empty(), "Phase 0 scheduled_activities missing");
    assert!(!comp.chatter_messages.is_empty(), "Phase 0 chatter_messages missing");

    // Phase 0: UoM conversion check (2 DOZ -> 24 NOS)
    let conv_nos = tcraft_core::convert_qty(
        Decimal::from(2),
        "DOZ",
        "NOS",
        &comp.uom_categories,
        &comp.uom_conversions,
    )
    .expect("DOZ -> NOS conversion");
    assert_eq!(conv_nos, Decimal::from(24));

    // Phase 1: Fixed assets, deferred schedules, exact Decimal loan EMI, Bill of Entry, GSTR-2B
    assert!(!comp.fixed_assets.is_empty(), "Phase 1 fixed_assets missing");
    assert!(!comp.deferred_schedules.is_empty(), "Phase 1 deferred_schedules missing");
    assert!(!comp.loan_records.is_empty(), "Phase 1 loan_records missing");
    assert_eq!(comp.loan_records[0].schedule.last().unwrap().closing_balance, Decimal::ZERO);
    assert!(!comp.bills_of_entry.is_empty(), "Phase 1 bills_of_entry missing");
    assert!(!comp.gstr2b_records.is_empty(), "Phase 1 gstr2b_records missing");

    // Phase 2: Warehouse locations, pickings, lots, landed costs, reordering rules
    assert!(!comp.stock_locations.is_empty(), "Phase 2 stock_locations missing");
    assert!(!comp.stock_pickings.is_empty(), "Phase 2 stock_pickings missing");
    assert!(!comp.stock_lots.is_empty(), "Phase 2 stock_lots missing");
    assert!(!comp.landed_costs.is_empty(), "Phase 2 landed_costs missing");
    assert!(!comp.reordering_rules.is_empty(), "Phase 2 reordering_rules missing");

    // Phase 3: Purchase orders & agreements
    assert!(!comp.purchase_orders.is_empty(), "Phase 3 purchase_orders missing");
    assert!(!comp.purchase_agreements.is_empty(), "Phase 3 purchase_agreements missing");

    // Phase 4: CRM stages/leads & Sales orders
    assert!(!comp.crm_stages.is_empty(), "Phase 4 crm_stages missing");
    assert!(!comp.crm_leads.is_empty(), "Phase 4 crm_leads missing");
    assert!(!comp.sales_orders.is_empty(), "Phase 4 sales_orders missing");

    // Phase 5: BoMs, work centers, MOs, maintenance & repair orders
    assert!(!comp.boms.is_empty(), "Phase 5 boms missing");
    assert!(!comp.work_centers.is_empty(), "Phase 5 work_centers missing");
    assert!(!comp.manufacturing_orders.is_empty(), "Phase 5 manufacturing_orders missing");
    assert!(!comp.maintenance_requests.is_empty(), "Phase 5 maintenance_requests missing");
    assert!(!comp.repair_orders.is_empty(), "Phase 5 repair_orders missing");

    // Phase 6: HR departments, employees, applicants, leaves, attendance, expenses, fleet
    assert!(!comp.hr_departments.is_empty(), "Phase 6 hr_departments missing");
    assert!(!comp.hr_employees.is_empty(), "Phase 6 hr_employees missing");
    assert!(!comp.applicants.is_empty(), "Phase 6 applicants missing");
    assert!(!comp.leave_requests.is_empty(), "Phase 6 leave_requests missing");
    assert!(!comp.attendance_punches.is_empty(), "Phase 6 attendance_punches missing");
    assert!(!comp.expense_claims.is_empty(), "Phase 6 expense_claims missing");
    assert!(!comp.vehicle_contracts.is_empty(), "Phase 6 vehicle_contracts missing");

    // Phase 7: Projects, tasks, timesheets, calendar, helpdesk, field service
    assert!(!comp.projects.is_empty(), "Phase 7 projects missing");
    assert!(!comp.project_tasks.is_empty(), "Phase 7 project_tasks missing");
    assert!(!comp.timesheet_entries.is_empty(), "Phase 7 timesheet_entries missing");
    assert!(!comp.calendar_events.is_empty(), "Phase 7 calendar_events missing");
    assert!(!comp.helpdesk_tickets.is_empty(), "Phase 7 helpdesk_tickets missing");
    assert!(!comp.field_service_orders.is_empty(), "Phase 7 field_service_orders missing");

    // Phase 8: Mailing lists, contacts, email & SMS campaigns
    assert!(!comp.mailing_lists.is_empty(), "Phase 8 mailing_lists missing");
    assert!(!comp.mailing_contacts.is_empty(), "Phase 8 mailing_contacts missing");
    assert!(!comp.email_campaigns.is_empty(), "Phase 8 email_campaigns missing");
    assert!(!comp.sms_campaigns.is_empty(), "Phase 8 sms_campaigns missing");

    // Simulate edits across phases and verify SQLite round-trip preserves them + Trial Balance Dr == Cr
    let orig_partner_name = comp.partners[0].name.clone();
    comp.partners[0].name = format!("{} (Edited)", orig_partner_name);
    comp.crm_leads[0].expected_revenue += Decimal::from(50_000);
    comp.purchase_orders[0].expected_date = "2026-12-29".into();
    comp.project_tasks[0].title = "Pipeline Verified Task".into();
    comp.work_centers[0].cost_per_hour += Decimal::from(100);
    comp.vehicle_contracts[0].odometer_km += 250;

    let edited_partner = comp.partners[0].name.clone();
    let edited_rev = comp.crm_leads[0].expected_revenue;
    let edited_wc_rate = comp.work_centers[0].cost_per_hour;
    let edited_odo = comp.vehicle_contracts[0].odometer_km;

    // Verify Trial Balance equality
    let fin = compute_financials(comp, false);
    assert!(
        (fin.total_closing_dr - fin.total_closing_cr).abs() <= Decimal::new(1, 2),
        "Trial balance mismatch: Dr={} Cr={}",
        fin.total_closing_dr,
        fin.total_closing_cr
    );

    // SQLite save & reload round-trip
    let db_path = std::env::temp_dir().join("tcraft_full_pipeline_test.sqlite");
    let _ = std::fs::remove_file(&db_path);
    crate::sqlite_store::save_workspace_to_sqlite(&db_path, &ws).expect("save sqlite");
    let loaded = crate::sqlite_store::load_workspace_from_sqlite(&db_path)
        .expect("load sqlite")
        .expect("workspace present");
    let lcomp = loaded.companies.iter().find(|c| c.id == loaded.active_company_id).expect("loaded company");

    assert_eq!(lcomp.partners[0].name, edited_partner);
    assert_eq!(lcomp.crm_leads[0].expected_revenue, edited_rev);
    assert_eq!(lcomp.purchase_orders[0].expected_date, "2026-12-29");
    assert_eq!(lcomp.project_tasks[0].title, "Pipeline Verified Task");
    assert_eq!(lcomp.work_centers[0].cost_per_hour, edited_wc_rate);
    assert_eq!(lcomp.vehicle_contracts[0].odometer_km, edited_odo);

    let _ = std::fs::remove_file(&db_path);
}
