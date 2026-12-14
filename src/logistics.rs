//! Transport & Logistics ERP Modules (Sections 21–27):
//! Branch & Network Management, Vehicle/Driver Masters, LR (Lorry Receipt) Booking,
//! Trip & Dispatch Manifests, POD Delivery Tracking, Freight-to-Sales Invoice Conversion,
//! and Logistics MIS Dashboard.

use crate::gst::round2;
use crate::models::{
    BankTransactionType, Company, DrCr, LorryReceipt, LrStatus, Voucher, VoucherLedgerEntry,
    VoucherMode, VoucherType,
};
use std::collections::BTreeMap;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TripProfitability {
    pub trip_no: String,
    pub route: String,
    pub vehicle_reg: String,
    pub lr_revenue: f64,
    pub total_cost: f64,
    pub net_profit: f64,
    pub balance_payable: f64,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LogisticsMisSummary {
    pub total_lrs: usize,
    pub booked_count: usize,
    pub in_transit_count: usize,
    pub delivered_count: usize,
    pub unbilled_lr_count: usize,
    pub total_freight_revenue: f64,
    pub branch_revenue: Vec<(String, f64)>,
    pub route_revenue: Vec<(String, f64)>,
    pub trip_profits: Vec<TripProfitability>,
}

/// Computes Logistics MIS: LR status counts, unbilled LRs, Branch/Route revenue, and Trip P&L.
pub fn compute_logistics_mis(company: &Company) -> LogisticsMisSummary {
    let mut booked = 0usize;
    let mut in_transit = 0usize;
    let mut delivered = 0usize;
    let mut unbilled = 0usize;
    let mut total_freight = crate::models::Decimal::ZERO;
    let mut branch_map: BTreeMap<String, crate::models::Decimal> = BTreeMap::new();
    let mut route_map: BTreeMap<String, crate::models::Decimal> = BTreeMap::new();

    for lr in &company.lorry_receipts {
        if lr.status == LrStatus::Cancelled {
            continue;
        }
        match lr.status {
            LrStatus::Booked => booked += 1,
            LrStatus::InTransit => in_transit += 1,
            LrStatus::Delivered => delivered += 1,
            _ => {}
        }
        if lr.billed_voucher_id.is_none() {
            unbilled += 1;
        }
        total_freight = round2(total_freight + lr.total_freight);
        let b_key = if lr.branch_code.trim().is_empty() {
            "HQ".to_string()
        } else {
            lr.branch_code.trim().to_string()
        };
        *branch_map.entry(b_key).or_insert(crate::models::Decimal::ZERO) += lr.total_freight;
        let r_key = format!("{} -> {}", lr.from_station.trim(), lr.to_station.trim());
        *route_map.entry(r_key).or_insert(crate::models::Decimal::ZERO) += lr.total_freight;
    }

    let mut trip_profits = Vec::new();
    for t in &company.trips {
        let lr_rev: crate::models::Decimal = company
            .lorry_receipts
            .iter()
            .filter(|lr| t.lr_ids.contains(&lr.id) && lr.status != LrStatus::Cancelled)
            .map(|lr| lr.total_freight)
            .sum();
        let cost = round2(t.hire_payable + t.diesel_expense + t.toll_parking + t.loading_unloading);
        let vreg = company
            .vehicles
            .iter()
            .find(|v| v.id == t.vehicle_id)
            .map(|v| v.reg_no.clone())
            .unwrap_or_else(|| t.vehicle_id.clone());
        trip_profits.push(TripProfitability {
            trip_no: t.trip_no.clone(),
            route: t.route.clone(),
            vehicle_reg: vreg,
            lr_revenue: crate::models::dec_to_f64(round2(lr_rev)),
            total_cost: crate::models::dec_to_f64(cost),
            net_profit: crate::models::dec_to_f64(round2(lr_rev - cost)),
            balance_payable: crate::models::dec_to_f64(round2((t.hire_payable - t.advance_paid).max(crate::models::Decimal::ZERO))),
        });
    }

    LogisticsMisSummary {
        total_lrs: company.lorry_receipts.len(),
        booked_count: booked,
        in_transit_count: in_transit,
        delivered_count: delivered,
        unbilled_lr_count: unbilled,
        total_freight_revenue: crate::models::dec_to_f64(total_freight),
        branch_revenue: branch_map.into_iter().map(|(k, v)| (k, crate::models::dec_to_f64(round2(v)))).collect(),
        route_revenue: route_map.into_iter().map(|(k, v)| (k, crate::models::dec_to_f64(round2(v)))).collect(),
        trip_profits,
    }
}

/// Converts an unbilled Lorry Receipt (LR) into a balanced Sales Voucher (Freight Billing).
pub fn convert_lr_to_sales_voucher(company: &mut Company, lr_id: &str) -> Result<String, String> {
    let lr: LorryReceipt = company
        .lorry_receipts
        .iter()
        .find(|x| x.id == lr_id)
        .cloned()
        .ok_or_else(|| "LR not found".to_string())?;
    if lr.billed_voucher_id.is_some() {
        return Err(format!("LR {} is already billed", lr.lr_number));
    }
    if lr.status == LrStatus::Cancelled {
        return Err(format!("LR {} is cancelled", lr.lr_number));
    }

    let party_id = if !lr.billing_party_id.trim().is_empty() {
        lr.billing_party_id.clone()
    } else {
        company
            .ledgers
            .iter()
            .find(|l| l.group == "Sundry Debtors")
            .map(|l| l.id.clone())
            .ok_or_else(|| "No Sundry Debtors ledger available for freight billing".to_string())?
    };

    let sales_id = company
        .ledgers
        .iter()
        .find(|l| l.group == "Sales Accounts" || l.group == "Direct Incomes")
        .map(|l| l.id.clone())
        .ok_or_else(|| "No Sales Accounts / Direct Incomes ledger found".to_string())?;

    let amt = round2(lr.total_freight);
    let vid = format!("v_lr_{}", chrono::Utc::now().timestamp_millis());
    let vno = format!("FRT/{}", lr.lr_number);

    company.vouchers.push(Voucher {
        id: vid.clone(),
        voucher_type: VoucherType::Sales,
        voucher_number: vno.clone(),
        date: lr.date.clone(),
        mode: VoucherMode::AccountingInvoice,
        party_ledger_id: party_id.clone(),
        sales_or_purchase_ledger_id: sales_id.clone(),
        place_of_supply: company.state.clone(),
        place_of_supply_code: company.state_code.clone(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry {
                ledger_id: party_id,
                drcr: DrCr::Dr,
                amount: amt,
                cost_centre: lr.branch_code.clone(),
            },
            VoucherLedgerEntry {
                ledger_id: sales_id,
                drcr: DrCr::Cr,
                amount: amt,
                cost_centre: lr.branch_code.clone(),
            },
        ],
        items: Vec::new(),
        total_taxable: amt,
        total_cgst: crate::models::Decimal::ZERO,
        total_sgst: crate::models::Decimal::ZERO,
        total_igst: crate::models::Decimal::ZERO,
        total_cess: crate::models::Decimal::ZERO,
        grand_total: amt,
        narration: format!(
            "Freight Bill against LR {} ({} -> {}, {} pkgs, {:.1} kg)",
            lr.lr_number, lr.from_station, lr.to_station, lr.packages, lr.charged_weight
        ),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: lr.eway_bill_no.clone(),
        bank_account_id: String::new(),
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: BankTransactionType::Cheque,
        round_off: crate::models::Decimal::ZERO,
        ..Default::default()
    });

    if let Some(target) = company.lorry_receipts.iter_mut().find(|x| x.id == lr_id) {
        target.billed_voucher_id = Some(vid);
    }
    Ok(vno)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounting::compute_financials;
    use crate::models::{BranchOffice, TripDispatch, VehicleMaster};
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_logistics_lr_trip_profitability_and_invoice_conversion() {
        let ws = create_default_workspace();
        let mut comp = ws.companies[0].clone();

        comp.branches.push(BranchOffice {
            id: "br_hyd".into(),
            code: "HYD".into(),
            name: "Hyderabad Hub".into(),
            city: "Hyderabad".into(),
            state_code: "36".into(),
        });
        comp.vehicles.push(VehicleMaster {
            id: "veh_1".into(),
            reg_no: "TS09UB1234".into(),
            owner_name: "Sri Sai Transports".into(),
            driver_name: "Ramesh".into(),
            driver_phone: "9848012345".into(),
            capacity_tons: crate::models::dec(16.0),
            is_owned: false,
        });
        comp.lorry_receipts.push(LorryReceipt {
            id: "lr_1".into(),
            lr_number: "HYD-001".into(),
            date: "2026-11-28".into(),
            branch_code: "HYD".into(),
            consignor: "Alpha Mfg".into(),
            consignee: "Beta Traders".into(),
            billing_party_id: String::new(),
            from_station: "Hyderabad".into(),
            to_station: "Mumbai".into(),
            packages: 40,
            goods_desc: "Industrial Valves".into(),
            actual_weight: crate::models::dec(2200.0),
            charged_weight: crate::models::dec(2500.0),
            freight_amount: crate::models::dec(22_000.0),
            hamali_loading: crate::models::dec(1_500.0),
            other_charges: crate::models::dec(500.0),
            total_freight: crate::models::dec(24_000.0),
            vehicle_id: "veh_1".into(),
            eway_bill_no: "EWB55667788".into(),
            status: LrStatus::Delivered,
            pod_ref: "POD-HYD-001".into(),
            shortage_damage_note: String::new(),
            billed_voucher_id: None,
        });
        comp.trips.push(TripDispatch {
            id: "tr_1".into(),
            trip_no: "TRIP-01".into(),
            date: "2026-11-28".into(),
            vehicle_id: "veh_1".into(),
            branch_code: "HYD".into(),
            route: "Hyderabad -> Mumbai".into(),
            lr_ids: vec!["lr_1".into()],
            hire_payable: crate::models::dec(14_000.0),
            diesel_expense: crate::models::dec(3_500.0),
            toll_parking: crate::models::dec(800.0),
            loading_unloading: crate::models::dec(700.0),
            advance_paid: crate::models::dec(5_000.0),
            settled: false,
        });

        let mis = compute_logistics_mis(&comp);
        assert_eq!(mis.total_lrs, 1);
        assert_eq!(mis.delivered_count, 1);
        assert_eq!(mis.unbilled_lr_count, 1);
        assert_eq!(mis.total_freight_revenue, 24_000.0);
        assert_eq!(mis.trip_profits[0].total_cost, 19_000.0);
        assert_eq!(mis.trip_profits[0].net_profit, 5_000.0);
        assert_eq!(mis.trip_profits[0].balance_payable, 9_000.0);

        // Convert LR -> Sales Voucher and verify accounting balance holds
        let vno = convert_lr_to_sales_voucher(&mut comp, "lr_1").unwrap();
        assert_eq!(vno, "FRT/HYD-001");
        let mis2 = compute_logistics_mis(&comp);
        assert_eq!(mis2.unbilled_lr_count, 0);
        let fin = compute_financials(&comp, false);
        assert!((fin.total_closing_dr - fin.total_closing_cr).abs() < crate::models::dec(0.05));
    }
}
