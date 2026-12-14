use crate::sanitize_csv_cell;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TdsReturnType {
    Form24Q,
    Form26Q,
    Form27Q,
    Form27EQ,
}

impl TdsReturnType {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Form24Q => "24Q",
            Self::Form26Q => "26Q",
            Self::Form27Q => "27Q",
            Self::Form27EQ => "27EQ",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TdsDeducteeRow {
    pub pan: String,
    pub name: String,
    pub section: String,
    pub gross_amount: Decimal,
    pub tds_deducted: Decimal,
    pub challan_no: String,
}

pub fn format_tds_fvu_csv(return_type: TdsReturnType, rows: &[TdsDeducteeRow]) -> String {
    let mut out = String::from("Form,PAN,Name,Section,GrossAmount,TdsDeducted,ChallanNo\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            return_type.code(),
            sanitize_csv_cell(&r.pan),
            sanitize_csv_cell(&r.name),
            sanitize_csv_cell(&r.section),
            r.gross_amount.round_dp(2),
            r.tds_deducted.round_dp(2),
            sanitize_csv_cell(&r.challan_no),
        ));
    }
    out
}
