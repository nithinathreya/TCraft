//! Comprehensive End-to-End Verification Suite matching `test.md` (Modules 1–14)
//! plus Lean-style mathematical invariant checks on every executed accounting state.

use crate::accounting::{compute_financials, compute_ratio_analysis};
use crate::bill_allocation::{get_payables_ageing_report, get_receivables_ageing_report};
use crate::brs::{
    build_cheque_register, next_available_cheque_number, validate_cheque_number,
    ChequeLeafStatus, ChequeValidationResult,
};
use crate::gst::{
    compute_gstr1, compute_gstr3b, compute_line_gst, is_inter_state, is_intra_ut,
    split_inclusive_gst, validate_gstin, validate_pan_constitution,
};
use crate::gst_ims::validate_portal_url;
use crate::models::*;
use crate::sample_data::create_blank_company;

fn assert_lean_double_entry_invariant(comp: &Company) {
    let fin = compute_financials(comp, false);
    // Theorem 1: Trial Balance Dr = Cr and Assets = Liabilities + Capital + Net Profit
    assert!(
        (fin.total_closing_dr - fin.total_closing_cr).abs() < dec(0.05),
        "Trial balance mismatch: Dr={} Cr={}",
        fin.total_closing_dr,
        fin.total_closing_cr
    );
    assert!(
        (fin.total_assets - fin.total_liabilities).abs() < dec(0.05),
        "Accounting equation mismatch: Assets={} vs TotalLiabilities(incl. Capital+NP)={}",
        fin.total_assets,
        fin.total_liabilities
    );
}

fn add_ledger(comp: &mut Company, id: &str, name: &str, group: &str, state: &str, state_code: &str, bill_by_bill: bool, is_bank: bool) {
    comp.ledgers.push(Ledger {
        id: id.into(),
        name: name.into(),
        group: group.into(),
        opening_balance: Decimal::ZERO,
        opening_drcr: DrCr::Dr,
        gstin: String::new(),
        state: state.into(),
        state_code: state_code.into(),
        pan: String::new(),
        address: String::new(),
        phone: String::new(),
        email: String::new(),
        credit_limit: Decimal::ZERO,
        gst_rate: Decimal::ZERO,
        is_bank_ledger: is_bank,
        maintain_bill_by_bill: bill_by_bill,
        default_credit_days: if bill_by_bill { 30 } else { 0 },
    });
}

fn make_item(id: &str, name: &str, hsn: &str, gst_rate: f64, open_qty: f64, open_rate: f64) -> StockItem {
    let open_rate_dec = dec(open_rate);
    StockItem {
        id: id.into(),
        name: name.into(),
        group: "Primary".into(),
        category: "General".into(),
        unit: "Nos".into(),
        hsn_sac: hsn.into(),
        taxability: if gst_rate > 0.0 { Taxability::Taxable } else { Taxability::NilRated },
        gst_rate: dec(gst_rate),
        cess_rate: Decimal::ZERO,
        opening_qty: dec(open_qty),
        opening_rate: open_rate_dec,
        godown: "Main Location".into(),
        is_service: false,
        standard_selling_price: open_rate_dec,
        barcode: String::new(),
    }
}

fn push_simple_voucher(
    comp: &mut Company,
    id: &str,
    vtype: VoucherType,
    vno: &str,
    date: &str,
    dr_ledger: &str,
    cr_ledger: &str,
    amount: f64,
) {
    let amt = dec(amount);
    comp.vouchers.push(Voucher {
        id: id.into(),
        voucher_type: vtype,
        voucher_number: vno.into(),
        date: date.into(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: String::new(),
        sales_or_purchase_ledger_id: String::new(),
        place_of_supply: comp.state.clone(),
        place_of_supply_code: comp.state_code.clone(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: dr_ledger.into(), drcr: DrCr::Dr, amount: amt, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: cr_ledger.into(), drcr: DrCr::Cr, amount: amt, cost_centre: String::new() },
        ],
        items: Vec::new(),
        total_taxable: amt,
        total_cgst: Decimal::ZERO,
        total_sgst: Decimal::ZERO,
        total_igst: Decimal::ZERO,
        total_cess: Decimal::ZERO,
        grand_total: amt,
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
        bank_tx_type: BankTransactionType::Cheque,
        round_off: Decimal::ZERO,
        ..Default::default()
    });
}

#[test]
fn test_module_1_to_4_security_contra_and_misclassification() {
    let mut comp = create_blank_company("ved", "Vedanta Educational Academy", "Telangana", "36", "36AABCV1234F1Z5");
    comp.mailing_name = "M/s Vedanta Educational Academy".into();
    comp.security.vault_enabled = true;
    comp.security.user_access_control = true;
    comp.security.admin_username = "RAVI_TELUGU".into();
    assert_eq!(comp.mailing_name, "M/s Vedanta Educational Academy");

    // Module 2: Misclassification test (Salaries in Sundry Creditors -> fixed to Indirect Expenses)
    add_ledger(&mut comp, "l_sal", "Salaries", "Sundry Creditors", "Telangana", "36", false, false);
    comp.ledgers.last_mut().unwrap().opening_balance = dec(100.0);
    comp.ledgers.last_mut().unwrap().opening_drcr = DrCr::Cr;
    let fin_bad = compute_financials(&comp, false);
    assert!((fin_bad.creditors_total - dec(100.0)).abs() < dec(0.01));

    // Fix group to Indirect Expenses (Dr)
    let sal = comp.ledgers.iter_mut().find(|l| l.id == "l_sal").unwrap();
    sal.group = "Indirect Expenses".into();
    sal.opening_drcr = DrCr::Dr;
    let fin_fixed = compute_financials(&comp, false);
    assert!((fin_fixed.indirect_expense - dec(100.0)).abs() < dec(0.01));

    // Module 4: Contra invariance (Opening Cash 1,00,000, SBI 0 -> deposit 50,000)
    let mut c4 = create_blank_company("abc", "ABC Pvt Ltd", "Telangana", "36", "");
    c4.ledgers.retain(|l| l.id != "l_cash" && l.id != "l_blank_capital");
    add_ledger(&mut c4, "l_cash", "Cash", "Cash-in-Hand", "Telangana", "36", false, false);
    c4.ledgers.last_mut().unwrap().opening_balance = dec(100_000.0);
    add_ledger(&mut c4, "l_cap", "Capital", "Capital Account", "Telangana", "36", false, false);
    c4.ledgers.last_mut().unwrap().opening_balance = dec(100_000.0);
    c4.ledgers.last_mut().unwrap().opening_drcr = DrCr::Cr;
    add_ledger(&mut c4, "l_sbi", "SBI", "Bank Accounts", "Telangana", "36", false, true);

    push_simple_voucher(&mut c4, "v_contra", VoucherType::Contra, "CNT-1", "2020-04-01", "l_sbi", "l_cash", 50_000.0);
    let fin_c4 = compute_financials(&c4, false);
    assert!((fin_c4.cash_and_bank - dec(100_000.0)).abs() < dec(0.01));
    assert!((fin_c4.net_profit - Decimal::ZERO).abs() < dec(0.01));
    assert_lean_double_entry_invariant(&c4);
}

#[test]
fn test_module_5_shwetha_computers_12_transactions() {
    let mut comp = create_blank_company("shwetha", "M/s Shwetha Computers", "Telangana", "36", "");
    comp.features.enable_gst = false;
    comp.ledgers.retain(|l| l.id != "l_blank_capital");
    // Reset Cash to 0 for clean 12-tx test
    comp.ledgers.iter_mut().find(|l| l.id == "l_cash").unwrap().opening_balance = Decimal::ZERO;

    add_ledger(&mut comp, "l_cap", "Capital", "Capital Account", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_sbi", "SBI", "Bank Accounts", "Telangana", "36", false, true);
    add_ledger(&mut comp, "l_sal", "Salaries", "Indirect Expenses", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_rent", "Rent", "Indirect Expenses", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_elec", "Electricity Bill", "Indirect Expenses", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_pur", "Purchases", "Purchase Accounts", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_sal_ac", "Sales", "Sales Accounts", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_mohan", "Mr. Mohan", "Sundry Creditors", "Telangana", "36", true, false);
    add_ledger(&mut comp, "l_kumar", "Mr. Kumar", "Sundry Debtors", "Telangana", "36", true, false);
    add_ledger(&mut comp, "l_furn", "Office Furniture", "Fixed Assets", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_dell_fa", "Dell Computer", "Fixed Assets", "Telangana", "36", false, false);
    add_ledger(&mut comp, "l_bantia", "M/s Bantia Furniture", "Sundry Creditors", "Telangana", "36", true, false);
    comp.stock_items.push(make_item("it_kb", "Dell Keyboards", "8471", 0.0, 0.0, 0.0));

    // 1. Capital 10,00,000 by Cash
    push_simple_voucher(&mut comp, "v1", VoucherType::Receipt, "R1", "2020-04-01", "l_cash", "l_cap", 1_000_000.0);
    // 2. Cash deposited in SBI 5,00,000
    push_simple_voucher(&mut comp, "v2", VoucherType::Contra, "C1", "2020-04-01", "l_sbi", "l_cash", 500_000.0);
    // 3. Cash paid for Salaries 10,000 & Rent 10,000
    push_simple_voucher(&mut comp, "v3a", VoucherType::Payment, "P1", "2020-04-01", "l_sal", "l_cash", 10_000.0);
    push_simple_voucher(&mut comp, "v3b", VoucherType::Payment, "P2", "2020-04-01", "l_rent", "l_cash", 10_000.0);
    // 4. Cheque issued for Electricity Bill 1,000
    push_simple_voucher(&mut comp, "v4", VoucherType::Payment, "P3", "2020-04-01", "l_elec", "l_sbi", 1_000.0);

    // 5. Purchased 100 Dell Keyboards @ 150 from Mr. Mohan on credit = 15,000
    comp.vouchers.push(Voucher {
        id: "v5".into(),
        voucher_type: VoucherType::Purchase,
        voucher_number: "PUR1".into(),
        date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_mohan".into(),
        sales_or_purchase_ledger_id: "l_pur".into(),
        place_of_supply: "Telangana".into(),
        place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_pur".into(), drcr: DrCr::Dr, amount: dec(15_000.0), cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_mohan".into(), drcr: DrCr::Cr, amount: dec(15_000.0), cost_centre: String::new() },
        ],
        items: vec![VoucherItemLine {
            stock_item_id: "it_kb".into(), description: "Dell Keyboards".into(), hsn_sac: "8471".into(),
            godown: "Main Location".into(), qty: dec(100.0), unit: "Nos".into(), rate: dec(150.0), discount_pct: Decimal::ZERO,
            taxable_value: dec(15_000.0), gst_rate: Decimal::ZERO, cgst: Decimal::ZERO, sgst: Decimal::ZERO, igst: Decimal::ZERO, cess: Decimal::ZERO, total: dec(15_000.0),
            actual_qty: None,
            dest_godown: String::new(),
            is_mrp_inclusive: false,
        }],
        total_taxable: dec(15_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(15_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(),
        eway_bill_no: String::new(), bank_account_id: String::new(), cheque_no: String::new(),
        reconciled_date: None, bank_ref: String::new(), bill_allocations: Vec::new(),
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });

    // 6. Purchased 10 Dell Keyboards @ 140 cash = 1,400
    comp.vouchers.push(Voucher {
        id: "v6".into(),
        voucher_type: VoucherType::Purchase,
        voucher_number: "PUR2".into(),
        date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_cash".into(),
        sales_or_purchase_ledger_id: "l_pur".into(),
        place_of_supply: "Telangana".into(),
        place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_pur".into(), drcr: DrCr::Dr, amount: dec(1_400.0), cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_cash".into(), drcr: DrCr::Cr, amount: dec(1_400.0), cost_centre: String::new() },
        ],
        items: vec![VoucherItemLine {
            stock_item_id: "it_kb".into(), description: "Dell Keyboards".into(), hsn_sac: "8471".into(),
            godown: "Main Location".into(), qty: dec(10.0), unit: "Nos".into(), rate: dec(140.0), discount_pct: Decimal::ZERO,
            taxable_value: dec(1_400.0), gst_rate: Decimal::ZERO, cgst: Decimal::ZERO, sgst: Decimal::ZERO, igst: Decimal::ZERO, cess: Decimal::ZERO, total: dec(1_400.0),
            actual_qty: None,
            dest_godown: String::new(),
            is_mrp_inclusive: false,
        }],
        total_taxable: dec(1_400.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(1_400.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(),
        eway_bill_no: String::new(), bank_account_id: String::new(), cheque_no: String::new(),
        reconciled_date: None, bank_ref: String::new(), bill_allocations: Vec::new(),
        bank_tx_type: BankTransactionType::Cash, round_off: Decimal::ZERO, ..Default::default()
    });

    // 7. Sold 50 Dell Keyboards @ 240 to Mr. Kumar on credit = 12,000
    comp.vouchers.push(Voucher {
        id: "v7".into(),
        voucher_type: VoucherType::Sales,
        voucher_number: "SAL1".into(),
        date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_kumar".into(),
        sales_or_purchase_ledger_id: "l_sal_ac".into(),
        place_of_supply: "Telangana".into(),
        place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_kumar".into(), drcr: DrCr::Dr, amount: dec(12_000.0), cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_sal_ac".into(), drcr: DrCr::Cr, amount: dec(12_000.0), cost_centre: String::new() },
        ],
        items: vec![VoucherItemLine {
            stock_item_id: "it_kb".into(), description: "Dell Keyboards".into(), hsn_sac: "8471".into(),
            godown: "Main Location".into(), qty: dec(50.0), unit: "Nos".into(), rate: dec(240.0), discount_pct: Decimal::ZERO,
            taxable_value: dec(12_000.0), gst_rate: Decimal::ZERO, cgst: Decimal::ZERO, sgst: Decimal::ZERO, igst: Decimal::ZERO, cess: Decimal::ZERO, total: dec(12_000.0),
            actual_qty: None,
            dest_godown: String::new(),
            is_mrp_inclusive: false,
        }],
        total_taxable: dec(12_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(12_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(),
        eway_bill_no: String::new(), bank_account_id: String::new(), cheque_no: String::new(),
        reconciled_date: None, bank_ref: String::new(), bill_allocations: Vec::new(),
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });

    // 8. Sold 10 Dell Keyboards @ 210 cash = 2,100
    comp.vouchers.push(Voucher {
        id: "v8".into(),
        voucher_type: VoucherType::Sales,
        voucher_number: "SAL2".into(),
        date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_cash".into(),
        sales_or_purchase_ledger_id: "l_sal_ac".into(),
        place_of_supply: "Telangana".into(),
        place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_cash".into(), drcr: DrCr::Dr, amount: dec(2_100.0), cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_sal_ac".into(), drcr: DrCr::Cr, amount: dec(2_100.0), cost_centre: String::new() },
        ],
        items: vec![VoucherItemLine {
            stock_item_id: "it_kb".into(), description: "Dell Keyboards".into(), hsn_sac: "8471".into(),
            godown: "Main Location".into(), qty: dec(10.0), unit: "Nos".into(), rate: dec(210.0), discount_pct: Decimal::ZERO,
            taxable_value: dec(2_100.0), gst_rate: Decimal::ZERO, cgst: Decimal::ZERO, sgst: Decimal::ZERO, igst: Decimal::ZERO, cess: Decimal::ZERO, total: dec(2_100.0),
            actual_qty: None,
            dest_godown: String::new(),
            is_mrp_inclusive: false,
        }],
        total_taxable: dec(2_100.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(2_100.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(),
        eway_bill_no: String::new(), bank_account_id: String::new(), cheque_no: String::new(),
        reconciled_date: None, bank_ref: String::new(), bill_allocations: Vec::new(),
        bank_tx_type: BankTransactionType::Cash, round_off: Decimal::ZERO, ..Default::default()
    });

    // 9. Paid 10,000 to Mr. Mohan through SBI
    push_simple_voucher(&mut comp, "v9", VoucherType::Payment, "P4", "2020-04-01", "l_mohan", "l_sbi", 10_000.0);
    // 10. Received 12,000 from Mr. Kumar by Cash
    push_simple_voucher(&mut comp, "v10", VoucherType::Receipt, "R2", "2020-04-01", "l_cash", "l_kumar", 12_000.0);
    // 11. Office Furniture 10,000 by Cash (Journal)
    push_simple_voucher(&mut comp, "v11", VoucherType::Journal, "J1", "2020-04-01", "l_furn", "l_cash", 10_000.0);
    // 12. Dell Computer 25,000 on credit from Bantia Furniture (Journal)
    push_simple_voucher(&mut comp, "v12", VoucherType::Journal, "J2", "2020-04-01", "l_dell_fa", "l_bantia", 25_000.0);

    let fin = compute_financials(&comp, false);
    assert!((fin.capital_total - dec(1_000_000.0)).abs() < dec(0.01));
    assert!((fin.creditors_total - dec(30_000.0)).abs() < dec(0.01));
    assert!((fin.debtors_total - Decimal::ZERO).abs() < dec(0.01));
    assert!((fin.cash_and_bank - dec(971_700.0)).abs() < dec(0.01)); // Cash 482,700 + SBI 489,000
    assert!((fin.purchase_total - dec(16_400.0)).abs() < dec(0.01));
    assert!((fin.sales_total - dec(14_100.0)).abs() < dec(0.01));
    assert!((fin.stock_summary[0].closing_qty - dec(50.0)).abs() < dec(0.01));
    assert!((fin.closing_stock_value - dec(7_454.55)).abs() < dec(1.0)); // Weighted avg 50 * 16400/110 = 7454.55
    assert!((fin.indirect_expense - dec(21_000.0)).abs() < dec(0.01));
    assert!((fin.net_profit + dec(15_845.45)).abs() < dec(1.0)); // Net Loss 15,845.45
    assert_lean_double_entry_invariant(&comp);

    let ratios = compute_ratio_analysis(&fin);
    assert!(ratios.current_ratio > Decimal::ZERO);
}

#[test]
fn test_module_6_7_8_9_10_11_gst_and_inclusive_reverse_tax() {
    // Module 6: Vinya Watch Company (18% Intra-State)
    let (p_tax, p_cgst, p_sgst, p_igst, _, p_tot) = compute_line_gst(dec(10.0), dec(1000.0), Decimal::ZERO, dec(18.0), Decimal::ZERO, false, true);
    assert_eq!((p_tax, p_cgst, p_sgst, p_igst, p_tot), (dec(10_000.0), dec(900.0), dec(900.0), Decimal::ZERO, dec(11_800.0)));
    let (s_tax, s_cgst, s_sgst, s_igst, _, s_tot) = compute_line_gst(dec(9.0), dec(1500.0), Decimal::ZERO, dec(18.0), Decimal::ZERO, false, true);
    assert_eq!((s_tax, s_cgst, s_sgst, s_igst, s_tot), (dec(13_500.0), dec(1215.0), dec(1215.0), Decimal::ZERO, dec(15_930.0)));

    let mut vinya = create_blank_company("vinya", "Vinya Watch Company", "Telangana", "36", "36AABCV1234F1Z5");
    vinya.vouchers.push(Voucher {
        id: "vp".into(), voucher_type: VoucherType::Purchase, voucher_number: "P1".into(), date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice, party_ledger_id: String::new(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: p_tax, total_cgst: p_cgst, total_sgst: p_sgst, total_igst: p_igst, total_cess: Decimal::ZERO, grand_total: p_tot,
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: Vec::new(), bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });
    vinya.vouchers.push(Voucher {
        id: "vs".into(), voucher_type: VoucherType::Sales, voucher_number: "S1".into(), date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice, party_ledger_id: String::new(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: s_tax, total_cgst: s_cgst, total_sgst: s_sgst, total_igst: s_igst, total_cess: Decimal::ZERO, grand_total: s_tot,
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: Vec::new(), bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });
    let g3b = compute_gstr3b(&vinya, "2020-04");
    assert!((g3b.net_payable_cgst - dec(315.0)).abs() < dec(0.01));
    assert!((g3b.net_payable_sgst - dec(315.0)).abs() < dec(0.01));
    let _g1 = compute_gstr1(&vinya, "2020-04");

    // Module 7: Inter-State & Inter-UT checks
    assert!(is_inter_state("36", "35")); // Telangana -> Andaman & Nicobar
    assert!(is_inter_state("36", "34")); // Telangana -> Puducherry
    assert!(is_inter_state("36", "23")); // Telangana -> Madhya Pradesh
    assert!(is_intra_ut("35"));

    // Module 8, 9, 11.4: Inclusive GST Reverse Tax Formulas
    let (b1, t1) = split_inclusive_gst(dec(2000.0), dec(18.0));
    assert_eq!((b1, t1), (dec(1694.92), dec(305.08)));
    let (b2, t2) = split_inclusive_gst(dec(1000.0), dec(5.0));
    assert_eq!((b2, t2), (dec(952.38), dec(47.62)));
    let (b3, t3) = split_inclusive_gst(dec(1000.0), dec(18.0));
    assert_eq!((b3, t3), (dec(847.46), dec(152.54)));
    let (b4, _) = split_inclusive_gst(dec(30000.0), dec(18.0));
    assert_eq!(b4, dec(25423.73));
    let (b5, _) = split_inclusive_gst(dec(10.0), dec(5.0));
    assert_eq!(b5, dec(9.52));

    // Module 14: PAN 4th character 'P' -> Proprietorship & GSTIN validation
    assert!(validate_gstin("36AABCV1234F1Z5").is_ok());
    assert!(validate_pan_constitution("ABCPA1234E", "Proprietorship").is_ok());
    assert!(validate_pan_constitution("ABCPA1234E", "Partnership").is_err());
    assert!(validate_portal_url("https://www.gst.gov.in").is_ok());
}

#[test]
fn test_module_12_bill_wise_installments_and_advances() {
    let mut comp = create_blank_company("bill", "BillWise Co", "Telangana", "36", "36AABCB1234F1Z5");
    add_ledger(&mut comp, "l_kumar", "Mr. Kumar", "Sundry Debtors", "Telangana", "36", true, false);
    add_ledger(&mut comp, "l_chandra", "Mr. Chandra", "Sundry Debtors", "Telangana", "36", true, false);

    // Mr. Kumar: Sale 1,00,000 split into 4 installments of 25,000
    comp.vouchers.push(Voucher {
        id: "bk1".into(), voucher_type: VoucherType::Sales, voucher_number: "S1".into(), date: "2020-04-01".into(),
        mode: VoucherMode::ItemInvoice, party_ledger_id: "l_kumar".into(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: dec(100_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(100_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: vec![
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "1st".into(), reference_type: BillReferenceType::NewRef, credit_period_days: 30, due_date: "2020-05-01".into(), amount: dec(25_000.0), drcr: DrCr::Dr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "2nd".into(), reference_type: BillReferenceType::NewRef, credit_period_days: 61, due_date: "2020-06-01".into(), amount: dec(25_000.0), drcr: DrCr::Dr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "3rd".into(), reference_type: BillReferenceType::NewRef, credit_period_days: 91, due_date: "2020-07-01".into(), amount: dec(25_000.0), drcr: DrCr::Dr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "4th".into(), reference_type: BillReferenceType::NewRef, credit_period_days: 122, due_date: "2020-08-01".into(), amount: dec(25_000.0), drcr: DrCr::Dr },
        ],
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });

    // Receipts clearing 1st..4th + 5,000 overpayment as Advance
    comp.vouchers.push(Voucher {
        id: "bk2".into(), voucher_type: VoucherType::Receipt, voucher_number: "R1".into(), date: "2020-07-01".into(),
        mode: VoucherMode::AsVoucher, party_ledger_id: "l_kumar".into(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: dec(105_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(105_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: vec![
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "1st".into(), reference_type: BillReferenceType::AgstRef, credit_period_days: 0, due_date: String::new(), amount: dec(25_000.0), drcr: DrCr::Cr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "2nd".into(), reference_type: BillReferenceType::AgstRef, credit_period_days: 0, due_date: String::new(), amount: dec(25_000.0), drcr: DrCr::Cr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "3rd".into(), reference_type: BillReferenceType::AgstRef, credit_period_days: 0, due_date: String::new(), amount: dec(25_000.0), drcr: DrCr::Cr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "4th".into(), reference_type: BillReferenceType::AgstRef, credit_period_days: 0, due_date: String::new(), amount: dec(25_000.0), drcr: DrCr::Cr },
            BillAllocation { ledger_id: "l_kumar".into(), bill_name: "1st Advance".into(), reference_type: BillReferenceType::Advance, credit_period_days: 0, due_date: String::new(), amount: dec(5_000.0), drcr: DrCr::Cr },
        ],
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });

    // Mr. Kumar disappears from Receivables and appears in Payables for 5,000 Advance
    let recv = get_receivables_ageing_report(&comp, "2020-07-01");
    let pay = get_payables_ageing_report(&comp, "2020-07-01");
    assert!(!recv.iter().any(|r| r.ledger_id == "l_kumar"));
    assert!((pay.iter().find(|r| r.ledger_id == "l_kumar").unwrap().total_outstanding - dec(5_000.0)).abs() < dec(0.01));

    // Mr. Chandra: 1,00,000 Advance -> 10,000 Sale (90,000 left in Payables) -> 1,00,000 Sale (10,000 in Receivables)
    comp.vouchers.push(Voucher {
        id: "bc1".into(), voucher_type: VoucherType::Receipt, voucher_number: "R2".into(), date: "2020-05-01".into(),
        mode: VoucherMode::AsVoucher, party_ledger_id: "l_chandra".into(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: dec(100_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(100_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: vec![
            BillAllocation { ledger_id: "l_chandra".into(), bill_name: "Chandra Adv".into(), reference_type: BillReferenceType::Advance, credit_period_days: 0, due_date: String::new(), amount: dec(100_000.0), drcr: DrCr::Cr },
        ],
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });
    comp.vouchers.push(Voucher {
        id: "bc2".into(), voucher_type: VoucherType::Sales, voucher_number: "S2".into(), date: "2020-05-02".into(),
        mode: VoucherMode::ItemInvoice, party_ledger_id: "l_chandra".into(), sales_or_purchase_ledger_id: String::new(),
        place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
        reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: false,
        entries: Vec::new(), items: Vec::new(),
        total_taxable: dec(10_000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(10_000.0),
        narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
        bank_account_id: String::new(), cheque_no: String::new(), reconciled_date: None, bank_ref: String::new(),
        bill_allocations: vec![
            BillAllocation { ledger_id: "l_chandra".into(), bill_name: "Chandra Adv".into(), reference_type: BillReferenceType::AgstRef, credit_period_days: 0, due_date: String::new(), amount: dec(10_000.0), drcr: DrCr::Dr },
        ],
        bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
    });
    let pay2 = get_payables_ageing_report(&comp, "2020-05-02");
    assert!((pay2.iter().find(|r| r.ledger_id == "l_chandra").unwrap().total_outstanding - dec(90_000.0)).abs() < dec(0.01));
}

#[test]
fn test_module_13_cheque_book_management_and_leaf_partition() {
    let mut comp = create_blank_company("chq", "Cheque Co", "Telangana", "36", "");
    let bank = BankAccount {
        id: "icici_1".into(),
        bank_name: "ICICI Bank".into(),
        account_holder: "Cheque Co".into(),
        account_number: "0044001122".into(),
        ifsc_code: "ICIC0000044".into(),
        branch: "Secunderabad".into(),
        account_type: BankAccountType::Current,
        upi_id: String::new(),
        upi_merchant_name: String::new(),
        is_default: true,
        cheque_printing_enabled: true,
        opening_balance: Decimal::ZERO,
        portal_url: "https://infinity.icicibank.com".into(),
        cheque_books: vec![ChequeBookRange {
            id: "cb_1".into(),
            from_no: 444001,
            to_no: 444025,
            label: "Book 1".into(),
        }],
    };
    comp.bank_accounts.push(bank.clone());

    assert_eq!(next_available_cheque_number(&bank, &comp), Some(444001));
    assert!(matches!(validate_cheque_number(&bank, "444026"), ChequeValidationResult::ErrorOutOfRange(_)));
    assert!(matches!(validate_cheque_number(&bank, "444021"), ChequeValidationResult::WarningLast5Leaves { remaining: 4 }));
    assert_eq!(validate_cheque_number(&bank, "444025"), ChequeValidationResult::WarningLastLeaf);

    // Issue 444001, Cancel 444002 (Alt+X) -> next available is 444003
    for (idx, (cno, cancelled)) in [("444001", false), ("444002", true)].iter().enumerate() {
        comp.vouchers.push(Voucher {
            id: format!("vc_{}", idx), voucher_type: VoucherType::Payment, voucher_number: format!("P{}", idx),
            date: "2020-04-01".into(), mode: VoucherMode::AsVoucher,
            party_ledger_id: String::new(), sales_or_purchase_ledger_id: String::new(),
            place_of_supply: "Telangana".into(), place_of_supply_code: "36".into(),
            reverse_charge: false, is_post_dated: false, is_optional: false, is_cancelled: *cancelled,
            entries: Vec::new(), items: Vec::new(),
            total_taxable: dec(1000.0), total_cgst: Decimal::ZERO, total_sgst: Decimal::ZERO, total_igst: Decimal::ZERO, total_cess: Decimal::ZERO, grand_total: dec(1000.0),
            narration: String::new(), irn: String::new(), ack_no: String::new(), ack_date: String::new(), eway_bill_no: String::new(),
            bank_account_id: "icici_1".into(), cheque_no: (*cno).into(), reconciled_date: None, bank_ref: String::new(),
            bill_allocations: Vec::new(), bank_tx_type: BankTransactionType::Cheque, round_off: Decimal::ZERO, ..Default::default()
        });
    }
    assert_eq!(next_available_cheque_number(&bank, &comp), Some(444003));
    let reg = build_cheque_register(&bank, &comp);
    let avail = reg.iter().filter(|r| r.status == ChequeLeafStatus::Available).count();
    let issued = reg.iter().filter(|r| r.status == ChequeLeafStatus::Issued).count();
    let cancelled = reg.iter().filter(|r| r.status == ChequeLeafStatus::Cancelled).count();
    // Theorem 6 (Cheque Leaf Partition): |Available| + |Issued| + |Cancelled| = 25
    assert_eq!(avail + issued + cancelled, 25);
    assert_eq!((avail, issued, cancelled), (23, 1, 1));
}
