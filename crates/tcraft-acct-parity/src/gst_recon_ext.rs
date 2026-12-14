use crate::gst_recon::ImsAction;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancelReasonCode {
    Duplicate,
    DataEntryMistake,
    OrderCancelled,
    Others,
}

impl CancelReasonCode {
    pub fn code(&self) -> u8 {
        match self {
            Self::Duplicate => 1,
            Self::DataEntryMistake => 2,
            Self::OrderCancelled => 3,
            Self::Others => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JointCancelRecord {
    pub voucher_id: String,
    pub irn_cancelled: bool,
    pub ewb_cancelled: bool,
    pub reason_code: u8,
    pub remarks: String,
}

/// Validates IMS action mandatory remarks & declared ITC bounds (`0 <= declared <= supplier_tax`).
pub fn validate_ims_action_and_itc(
    action: ImsAction,
    supplier_tax: Decimal,
    declared_itc: Decimal,
    remarks: &str,
) -> Result<Decimal, String> {
    if matches!(action, ImsAction::Pending | ImsAction::Reject) && remarks.trim().is_empty() {
        return Err("Remarks are mandatory when setting an IMS invoice to Pending or Reject.".into());
    }
    if declared_itc < Decimal::ZERO || declared_itc > supplier_tax {
        return Err(format!(
            "Declared ITC ({declared_itc}) must be between 0 and supplier tax ({supplier_tax})."
        ));
    }
    Ok((supplier_tax - declared_itc).round_dp(2))
}

/// Builds a portal-structured GSTR-3B JSON string incorporating net IMS ITC reductions.
pub fn build_gstr3b_portal_json(
    gstin: &str,
    ret_period: &str,
    outward_taxable: Decimal,
    outward_tax: Decimal,
    gross_itc: Decimal,
    itc_reduction: Decimal,
) -> String {
    let net_itc = (gross_itc - itc_reduction).max(Decimal::ZERO).round_dp(2);
    serde_json::json!({
        "gstin": gstin,
        "ret_period": ret_period,
        "sup_details": {
            "osup_det": {
                "txval": format!("{:.2}", outward_taxable.round_dp(2)),
                "tax": format!("{:.2}", outward_tax.round_dp(2))
            }
        },
        "itc_elg": {
            "itc_avl": format!("{:.2}", net_itc),
            "itc_red": format!("{:.2}", itc_reduction.round_dp(2))
        }
    })
    .to_string()
}

pub fn cancel_voucher_and_statutory(
    voucher_id: &str,
    has_irn: bool,
    has_ewb: bool,
    reason: CancelReasonCode,
    remarks: &str,
) -> Result<JointCancelRecord, String> {
    if remarks.trim().is_empty() {
        return Err("Cancellation remarks are required.".into());
    }
    Ok(JointCancelRecord {
        voucher_id: voucher_id.to_string(),
        irn_cancelled: has_irn,
        ewb_cancelled: has_ewb,
        reason_code: reason.code(),
        remarks: remarks.trim().to_string(),
    })
}

/// Detects duplicate `(party_gstin, voucher_number)` pairs and missing HSN/SAC codes.
pub fn detect_gst_uncertain_vouchers(
    vouchers: &[(String, String, String, String)], // (id, party_gstin, number, hsn)
) -> Vec<(String, String)> {
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut issues = Vec::new();
    for (id, gstin, num, hsn) in vouchers {
        let key = (gstin.trim().to_uppercase(), num.trim().to_uppercase());
        if !key.1.is_empty() && !seen.insert(key) {
            issues.push((id.clone(), format!("Duplicate invoice number '{num}' for GSTIN '{gstin}'")));
        }
        if hsn.trim().is_empty() {
            issues.push((id.clone(), format!("Missing HSN/SAC on voucher '{num}'")));
        }
    }
    issues
}
