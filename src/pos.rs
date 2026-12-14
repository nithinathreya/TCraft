use crate::gst::{compute_line_gst, round2};
use crate::models::{
    dec, BankTransactionType, Company, Decimal, DrCr, EditLogEntry, StockItem, Voucher,
    VoucherItemLine, VoucherLedgerEntry, VoucherMode, VoucherType,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosCartLine {
    pub item_id: String,
    pub item_name: String,
    pub hsn_sac: String,
    pub unit: String,
    pub qty: Decimal,
    pub rate: Decimal,
    pub discount_pct: Decimal,
    pub gst_rate: Decimal,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PosCartTotals {
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub taxable_total: Decimal,
    pub cgst_total: Decimal,
    pub sgst_total: Decimal,
    pub igst_total: Decimal,
    pub grand_total: Decimal,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PosTender {
    pub cash_amount: Decimal,
    pub upi_amount: Decimal,
    pub card_amount: Decimal,
    pub credit_note_amount: Decimal,
}

impl PosTender {
    pub fn total_tendered(&self) -> Decimal {
        round2(
            self.cash_amount.max(Decimal::ZERO)
                + self.upi_amount.max(Decimal::ZERO)
                + self.card_amount.max(Decimal::ZERO)
                + self.credit_note_amount.max(Decimal::ZERO),
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosHeldBill {
    pub id: String,
    pub label: String,
    pub party_ledger_id: String,
    pub party_name: String,
    pub held_at: String,
    pub lines: Vec<PosCartLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosShiftSession {
    pub id: String,
    pub cashier_username: String,
    pub opened_at: String,
    pub closed_at: Option<String>,
    pub opening_float: Decimal,
    pub cash_sales: Decimal,
    pub upi_sales: Decimal,
    pub card_sales: Decimal,
    pub cash_refunds: Decimal,
    pub bills_count: usize,
    pub counted_closing_cash: Option<Decimal>,
    pub is_open: bool,
}

impl PosShiftSession {
    pub fn expected_closing_cash(&self) -> Decimal {
        round2(self.opening_float + self.cash_sales - self.cash_refunds)
    }

    pub fn cash_variance(&self) -> Option<Decimal> {
        self.counted_closing_cash
            .map(|counted| round2(counted - self.expected_closing_cash()))
    }
}

pub fn lookup_stock_item_by_barcode<'a>(
    company: &'a Company,
    code: &str,
) -> Option<&'a StockItem> {
    let q = code.trim();
    if q.is_empty() {
        return None;
    }
    company
        .stock_items
        .iter()
        .find(|it| !it.barcode.trim().is_empty() && it.barcode.trim().eq_ignore_ascii_case(q))
        .or_else(|| {
            company
                .stock_items
                .iter()
                .find(|it| it.id.eq_ignore_ascii_case(q) || it.hsn_sac.eq_ignore_ascii_case(q))
        })
}

#[derive(Debug, Clone)]
pub enum BarcodeLookupResult {
    Local(StockItem),
    OpenFoodFacts(crate::openfoodfacts_lookup::OpenFoodFactsProduct),
}

/// Look up a barcode in local company stock first, falling back to Open Food Facts (`in.openfoodfacts.org`).
pub fn lookup_barcode_with_openfoodfacts(
    company: &Company,
    code: &str,
) -> Result<Option<BarcodeLookupResult>, String> {
    if let Some(local) = lookup_stock_item_by_barcode(company, code) {
        return Ok(Some(BarcodeLookupResult::Local(local.clone())));
    }
    match crate::openfoodfacts_lookup::lookup_barcode_or_name(code)? {
        Some(prod) => Ok(Some(BarcodeLookupResult::OpenFoodFacts(prod))),
        None => Ok(None),
    }
}

pub fn compute_pos_cart_totals(lines: &[PosCartLine], inter_state: bool) -> PosCartTotals {
    let mut tot = PosCartTotals::default();
    let hundred = Decimal::from(100);
    for line in lines {
        let gross = round2(line.qty.max(Decimal::ZERO) * line.rate.max(Decimal::ZERO));
        let disc = round2(gross * (line.discount_pct.clamp(Decimal::ZERO, hundred) / hundred));
        let taxable = round2(gross - disc);
        let (_, cgst, sgst, igst, _, _) =
            compute_line_gst(line.qty, line.rate, line.discount_pct, line.gst_rate, Decimal::ZERO, inter_state, true);
        tot.subtotal = round2(tot.subtotal + gross);
        tot.discount_total = round2(tot.discount_total + disc);
        tot.taxable_total = round2(tot.taxable_total + taxable);
        tot.cgst_total = round2(tot.cgst_total + cgst);
        tot.sgst_total = round2(tot.sgst_total + sgst);
        tot.igst_total = round2(tot.igst_total + igst);
    }
    tot.grand_total = round2(tot.taxable_total + tot.cgst_total + tot.sgst_total + tot.igst_total);
    tot
}

pub fn compute_tender_change_due(grand_total: Decimal, tender: &PosTender) -> Result<Decimal, String> {
    let total_paid = tender.total_tendered();
    if total_paid + dec(0.01) < grand_total {
        return Err(format!(
            "Tendered ₹ {:.2} is less than bill total ₹ {:.2}",
            total_paid, grand_total
        ));
    }
    Ok(round2((total_paid - grand_total).max(Decimal::ZERO)))
}

pub fn open_pos_shift(cashier: &str, opening_float: Decimal) -> PosShiftSession {
    let now = chrono::Local::now();
    PosShiftSession {
        id: format!("shift_{}", now.timestamp_millis()),
        cashier_username: if cashier.trim().is_empty() {
            "cashier".into()
        } else {
            cashier.trim().to_string()
        },
        opened_at: now.format("%Y-%m-%d %H:%M").to_string(),
        closed_at: None,
        opening_float: round2(opening_float.max(Decimal::ZERO)),
        cash_sales: Decimal::ZERO,
        upi_sales: Decimal::ZERO,
        card_sales: Decimal::ZERO,
        cash_refunds: Decimal::ZERO,
        bills_count: 0,
        counted_closing_cash: None,
        is_open: true,
    }
}

pub fn close_pos_shift(shift: &mut PosShiftSession, counted_cash: Decimal) {
    shift.counted_closing_cash = Some(round2(counted_cash.max(Decimal::ZERO)));
    shift.closed_at = Some(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string());
    shift.is_open = false;
}

/// Posts a balanced POS Sales Voucher into the Company and updates the active POS shift if provided.
pub fn post_pos_sale_voucher(
    company: &mut Company,
    lines: &[PosCartLine],
    party_ledger_id: &str,
    party_name: &str,
    tender: &PosTender,
    inter_state: bool,
    cashier: &str,
    active_shift: Option<&mut PosShiftSession>,
) -> Result<(Voucher, Decimal), String> {
    if lines.is_empty() {
        return Err("POS cart is empty".into());
    }
    let totals = compute_pos_cart_totals(lines, inter_state);
    if totals.grand_total <= Decimal::ZERO {
        return Err("POS bill total must be greater than zero".into());
    }
    let change_due = compute_tender_change_due(totals.grand_total, tender)?;

    let cash_ledger_id = company
        .ledgers
        .iter()
        .find(|l| l.group == "Cash-in-Hand" || l.name.to_lowercase().contains("cash"))
        .map(|l| l.id.clone())
        .unwrap_or_else(|| "l_cash".into());
    let bank_ledger_id = company
        .ledgers
        .iter()
        .find(|l| l.group == "Bank Accounts")
        .map(|l| l.id.clone())
        .unwrap_or_else(|| cash_ledger_id.clone());
    let sales_ledger_id = company
        .ledgers
        .iter()
        .find(|l| l.group == "Sales Accounts")
        .map(|l| l.id.clone())
        .unwrap_or_else(|| "l_sales".into());
    let cgst_id = company
        .ledgers
        .iter()
        .find(|l| l.name.to_uppercase().contains("CGST"))
        .map(|l| l.id.clone())
        .unwrap_or_else(|| "l_cgst".into());
    let sgst_id = company
        .ledgers
        .iter()
        .find(|l| l.name.to_uppercase().contains("SGST"))
        .map(|l| l.id.clone())
        .unwrap_or_else(|| "l_sgst".into());
    let igst_id = company
        .ledgers
        .iter()
        .find(|l| l.name.to_uppercase().contains("IGST"))
        .map(|l| l.id.clone())
        .unwrap_or_else(|| "l_igst".into());

    let eps = dec(0.001);
    let mut entries = Vec::new();
    // Net cash kept after giving change
    let net_cash = round2((tender.cash_amount - change_due).max(Decimal::ZERO));
    let digital = round2(tender.upi_amount + tender.card_amount);
    let credit_note = round2(tender.credit_note_amount);

    if net_cash > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: cash_ledger_id.clone(),
            drcr: DrCr::Dr,
            amount: net_cash,
            cost_centre: String::new(),
        });
    }
    if digital > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: bank_ledger_id.clone(),
            drcr: DrCr::Dr,
            amount: digital,
            cost_centre: String::new(),
        });
    }
    if credit_note > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: party_ledger_id.to_string(),
            drcr: DrCr::Dr,
            amount: credit_note,
            cost_centre: String::new(),
        });
    }

    // Balance rounding delta if needed
    let dr_sum: Decimal = entries.iter().map(|e| e.amount).sum();
    let delta = round2(totals.grand_total - dr_sum);
    if delta.abs() >= dec(0.01) {
        if let Some(first) = entries.first_mut() {
            first.amount = round2(first.amount + delta);
        } else {
            entries.push(VoucherLedgerEntry {
                ledger_id: cash_ledger_id,
                drcr: DrCr::Dr,
                amount: totals.grand_total,
                cost_centre: String::new(),
            });
        }
    }

    entries.push(VoucherLedgerEntry {
        ledger_id: sales_ledger_id.clone(),
        drcr: DrCr::Cr,
        amount: totals.taxable_total,
        cost_centre: String::new(),
    });
    if totals.cgst_total > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: cgst_id,
            drcr: DrCr::Cr,
            amount: totals.cgst_total,
            cost_centre: String::new(),
        });
    }
    if totals.sgst_total > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: sgst_id,
            drcr: DrCr::Cr,
            amount: totals.sgst_total,
            cost_centre: String::new(),
        });
    }
    if totals.igst_total > eps {
        entries.push(VoucherLedgerEntry {
            ledger_id: igst_id,
            drcr: DrCr::Cr,
            amount: totals.igst_total,
            cost_centre: String::new(),
        });
    }

    let items: Vec<VoucherItemLine> = lines
        .iter()
        .map(|l| {
            let (taxable, cgst, sgst, igst, cess, line_total) =
                compute_line_gst(l.qty, l.rate, l.discount_pct, l.gst_rate, Decimal::ZERO, inter_state, company.features.enable_gst);
            VoucherItemLine {
                stock_item_id: l.item_id.clone(),
                description: l.item_name.clone(),
                hsn_sac: l.hsn_sac.clone(),
                godown: "Main Location".into(),
                qty: l.qty,
                unit: l.unit.clone(),
                rate: l.rate,
                discount_pct: l.discount_pct,
                taxable_value: taxable,
                gst_rate: l.gst_rate,
                cgst,
                sgst,
                igst,
                cess,
                total: line_total,
                actual_qty: None,
                dest_godown: String::new(),
                is_mrp_inclusive: false,
            }
        })
        .collect();

    let next_num = company
        .vouchers
        .iter()
        .filter(|v| v.voucher_type == VoucherType::Sales)
        .count()
        + 1;
    let v_no = format!("POS/{:04}", next_num);
    let now = chrono::Local::now();
    let v = Voucher {
        id: format!("pos_{}", now.timestamp_millis()),
        voucher_type: VoucherType::Sales,
        voucher_number: v_no.clone(),
        date: now.format("%Y-%m-%d").to_string(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: party_ledger_id.to_string(),
        sales_or_purchase_ledger_id: sales_ledger_id,
        place_of_supply: company.state.clone(),
        place_of_supply_code: company.state_code.clone(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries,
        items,
        total_taxable: totals.taxable_total,
        total_cgst: totals.cgst_total,
        total_sgst: totals.sgst_total,
        total_igst: totals.igst_total,
        total_cess: Decimal::ZERO,
        grand_total: totals.grand_total,
        narration: format!(
            "POS Sale by {} ({}) | Cash: ₹{:.2}, UPI: ₹{:.2}, Card: ₹{:.2}, Change: ₹{:.2}",
            cashier, party_name, net_cash, tender.upi_amount, tender.card_amount, change_due
        ),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: bank_ledger_id,
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: if tender.upi_amount > Decimal::ZERO {
            BankTransactionType::EFundTransfer
        } else if tender.card_amount > Decimal::ZERO {
            BankTransactionType::Card
        } else {
            BankTransactionType::Cash
        },
        round_off: Decimal::ZERO,
        ..Default::default()
    };

    company.vouchers.push(v.clone());
    if company.security.edit_log_enabled {
        let mut after_snapshot = std::collections::BTreeMap::new();
        after_snapshot.insert("voucher_number".into(), v_no.clone());
        after_snapshot.insert("grand_total".into(), totals.grand_total.round_dp(2).to_string());
        after_snapshot.insert("party".into(), party_name.to_string());
        company.edit_logs.push(EditLogEntry {
            timestamp: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            action: "Created".into(),
            entity_type: "POS Voucher".into(),
            entity_id: v.id.clone(),
            summary: format!("POS Bill {} for ₹ {:.2} ({})", v_no, totals.grand_total, party_name),
            user: cashier.to_string(),
            version: 1,
        before_snapshot: std::collections::BTreeMap::new(),
            after_snapshot,
        });
    }

    if let Some(shift) = active_shift {
        shift.cash_sales = round2(shift.cash_sales + net_cash);
        shift.upi_sales = round2(shift.upi_sales + tender.upi_amount);
        shift.card_sales = round2(shift.card_sales + tender.card_amount);
        shift.bills_count += 1;
    }

    Ok((v, change_due))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_pos_cart_tender_and_shift_reconciliation() {
        let mut ws = create_default_workspace();
        let comp = &mut ws.companies[0];
        let mut shift = open_pos_shift("cashier1", dec(5000.0));

        let lines = vec![PosCartLine {
            item_id: "i1".into(),
            item_name: "Laptop Pro".into(),
            hsn_sac: "8471".into(),
            unit: "Nos".into(),
            qty: dec(2.0),
            rate: dec(1000.0),
            discount_pct: dec(10.0),
            gst_rate: dec(18.0),
        }];
        let totals = compute_pos_cart_totals(&lines, false);
        assert_eq!(totals.subtotal, dec(2000.0));
        assert_eq!(totals.discount_total, dec(200.0));
        assert_eq!(totals.taxable_total, dec(1800.0));
        assert_eq!(totals.cgst_total, dec(162.0));
        assert_eq!(totals.sgst_total, dec(162.0));
        assert_eq!(totals.grand_total, dec(2124.0));

        let tender = PosTender {
            cash_amount: dec(1200.0),
            upi_amount: dec(1000.0),
            card_amount: Decimal::ZERO,
            credit_note_amount: Decimal::ZERO,
        };
        let (v, change) = post_pos_sale_voucher(
            comp,
            &lines,
            "l_cash",
            "Walk-in Customer",
            &tender,
            false,
            "cashier1",
            Some(&mut shift),
        )
        .unwrap();

        assert_eq!(change, dec(76.0));
        let dr: Decimal = v.entries.iter().filter(|e| e.drcr == DrCr::Dr).map(|e| e.amount).sum();
        let cr: Decimal = v.entries.iter().filter(|e| e.drcr == DrCr::Cr).map(|e| e.amount).sum();
        assert!((dr - cr).abs() < dec(0.01));
        assert_eq!(shift.bills_count, 1);
        assert_eq!(shift.expected_closing_cash(), dec(5000.0 + 1124.0));
        close_pos_shift(&mut shift, dec(6124.0));
        assert_eq!(shift.cash_variance(), Some(Decimal::ZERO));
        assert!(!shift.is_open);

        // Verify barcode lookup on seeded stock item
        let by_bc = lookup_stock_item_by_barcode(comp, "8901234500011");
        assert!(by_bc.is_some());
        assert_eq!(by_bc.unwrap().id, "item_1");
        assert!(lookup_stock_item_by_barcode(comp, "NONEXISTENT_BC").is_none());
    }
}
