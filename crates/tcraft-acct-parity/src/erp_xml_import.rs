use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlImportSummary {
    pub groups_count: usize,
    pub ledgers_count: usize,
    pub stock_items_count: usize,
    pub godowns_count: usize,
    pub vouchers_count: usize,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
    pub balanced: bool,
}

/// Lightweight parser counting core ERP XML entities and validating Trial Balance equality.
pub fn parse_erp_xml_summary(xml: &str) -> XmlImportSummary {
    let groups_count = xml.matches("<GROUP ").count() + xml.matches("<GROUP>").count();
    let ledgers_count = xml.matches("<LEDGER ").count() + xml.matches("<LEDGER>").count();
    let stock_items_count = xml.matches("<STOCKITEM ").count() + xml.matches("<STOCKITEM>").count();
    let godowns_count = xml.matches("<GODOWN ").count() + xml.matches("<GODOWN>").count();
    let vouchers_count = xml.matches("<VOUCHER ").count() + xml.matches("<VOUCHER>").count();

    let mut total_dr = Decimal::ZERO;
    let mut total_cr = Decimal::ZERO;
    let mut rest = xml;
    while let Some(start) = rest.find("<AMOUNT>") {
        let after = &rest[start + 8..];
        if let Some(end) = after.find("</AMOUNT>") {
            if let Ok(val) = after[..end].trim().parse::<Decimal>() {
                if val.is_sign_negative() {
                    total_dr += val.abs();
                } else {
                    total_cr += val;
                }
            }
            rest = &after[end + 9..];
        } else {
            break;
        }
    }
    total_dr = total_dr.round_dp(2);
    total_cr = total_cr.round_dp(2);
    XmlImportSummary {
        groups_count,
        ledgers_count,
        stock_items_count,
        godowns_count,
        vouchers_count,
        total_debit: total_dr,
        total_credit: total_cr,
        balanced: total_dr == total_cr,
    }
}
