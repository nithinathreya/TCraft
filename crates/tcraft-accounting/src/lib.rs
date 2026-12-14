//! Finance, Accounting & India GST domain models and services.

use chrono::{Datelike, Duration, NaiveDate};
use rust_decimal::prelude::*;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub use tcraft_core::*;

/// Round a `Decimal` to 2 decimal places using half-away-from-zero (Indian GST/accounting standard).
pub fn round2_dec(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
}

// ============================================================================
// 1. Lock Dates & Immutable Reversals
// ============================================================================

pub fn check_lock_dates(
    lock_date_all: Option<&str>,
    lock_date_tax: Option<&str>,
    lock_date_adviser: Option<&str>,
    voucher_date: &str,
    has_tax: bool,
    is_adviser: bool,
) -> Result<(), String> {
    if let Some(lock) = lock_date_all.filter(|s| !s.trim().is_empty()) {
        if voucher_date <= lock {
            return Err(format!(
                "Period locked for all users up to {lock} (voucher date: {voucher_date})."
            ));
        }
    }
    if has_tax {
        if let Some(lock) = lock_date_tax.filter(|s| !s.trim().is_empty()) {
            if voucher_date <= lock {
                return Err(format!(
                    "Tax period locked up to {lock} (voucher date: {voucher_date})."
                ));
            }
        }
    }
    if !is_adviser {
        if let Some(lock) = lock_date_adviser.filter(|s| !s.trim().is_empty()) {
            if voucher_date <= lock {
                return Err(format!(
                    "Adviser lock active up to {lock}; only Adviser role may modify {voucher_date}."
                ));
            }
        }
    }
    Ok(())
}

// ============================================================================
// 2. Fiscal Positions & Cash-Basis Taxes
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaxMapping {
    pub src_tax_rate: Decimal,
    pub dst_tax_rate: Decimal,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountMapping {
    pub src_ledger_id: String,
    pub dst_ledger_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FiscalPosition {
    pub id: String,
    pub name: String,
    pub country_code: String,
    pub state_code: String,
    pub auto_apply: bool,
    #[serde(default)]
    pub tax_mappings: Vec<TaxMapping>,
    #[serde(default)]
    pub account_mappings: Vec<AccountMapping>,
}

impl FiscalPosition {
    pub fn map_tax_rate(&self, rate: Decimal) -> Decimal {
        self.tax_mappings
            .iter()
            .find(|m| m.src_tax_rate == rate)
            .map(|m| m.dst_tax_rate)
            .unwrap_or(rate)
    }

    pub fn map_account<'a>(&'a self, ledger_id: &'a str) -> &'a str {
        self.account_mappings
            .iter()
            .find(|m| m.src_ledger_id == ledger_id)
            .map(|m| m.dst_ledger_id.as_str())
            .unwrap_or(ledger_id)
    }
}

pub fn resolve_fiscal_position<'a>(
    positions: &'a [FiscalPosition],
    country_code: &str,
    state_code: &str,
) -> Option<&'a FiscalPosition> {
    positions.iter().find(|fp| {
        fp.auto_apply
            && (fp.country_code.is_empty()
                || fp.country_code.eq_ignore_ascii_case(country_code))
            && (fp.state_code.is_empty() || fp.state_code.eq_ignore_ascii_case(state_code))
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CashBasisTaxEntry {
    pub id: String,
    pub invoice_voucher_id: String,
    pub payment_voucher_id: String,
    pub date: String,
    pub tax_amount: Decimal,
    pub transition_ledger_id: String,
    pub target_tax_ledger_id: String,
    pub posted: bool,
}

// ============================================================================
// 3. Payment Terms & AR Follow-Ups
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentTermValueKind {
    Percent,
    Fixed,
    Balance,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaymentTermLine {
    pub value_kind: PaymentTermValueKind,
    pub value: Decimal,
    pub days: i32,
    pub end_of_month: bool,
    pub early_discount_pct: Decimal,
    pub early_discount_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaymentTerm {
    pub id: String,
    pub name: String,
    pub lines: Vec<PaymentTermLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstallmentDue {
    pub date: String,
    pub amount: Decimal,
    pub early_discount_date: Option<String>,
    pub early_discount_amount: Decimal,
}

fn add_days_and_eom(base: NaiveDate, days: i32, eom: bool) -> NaiveDate {
    let shifted = base + Duration::days(days as i64);
    if !eom {
        return shifted;
    }
    let (y, m) = (shifted.year(), shifted.month());
    let next_month = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(y, m + 1, 1)
    };
    next_month
        .and_then(|d| d.pred_opt())
        .unwrap_or(shifted)
}

pub fn compute_installments(
    term: &PaymentTerm,
    invoice_date: &str,
    total: Decimal,
) -> Vec<InstallmentDue> {
    let base = NaiveDate::parse_from_str(invoice_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
    let mut remaining = round2_dec(total);
    let mut out = Vec::with_capacity(term.lines.len());
    let hundred = Decimal::from(100);

    for (idx, line) in term.lines.iter().enumerate() {
        let is_last = idx + 1 == term.lines.len();
        let amount = match line.value_kind {
            PaymentTermValueKind::Balance => remaining,
            PaymentTermValueKind::Percent => {
                if is_last {
                    remaining
                } else {
                    round2_dec(total * line.value / hundred)
                }
            }
            PaymentTermValueKind::Fixed => {
                if is_last {
                    remaining
                } else {
                    round2_dec(line.value.min(remaining))
                }
            }
        };
        remaining = round2_dec((remaining - amount).max(Decimal::ZERO));
        let due_date = add_days_and_eom(base, line.days, line.end_of_month);
        let (early_date, early_amt) = if line.early_discount_pct > Decimal::ZERO
            && line.early_discount_days > 0
        {
            let d = base + Duration::days(line.early_discount_days as i64);
            let disc = round2_dec(amount * line.early_discount_pct / hundred);
            (Some(d.format("%Y-%m-%d").to_string()), disc)
        } else {
            (None, Decimal::ZERO)
        };
        out.push(InstallmentDue {
            date: due_date.format("%Y-%m-%d").to_string(),
            amount,
            early_discount_date: early_date,
            early_discount_amount: early_amt,
        });
    }
    out
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum FollowupChannel {
    Email,
    Sms,
    WhatsApp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FollowupLevel {
    pub id: String,
    pub name: String,
    pub days_overdue: i32,
    pub template_id: String,
    pub channel: FollowupChannel,
    pub auto_send: bool,
}

// ============================================================================
// 4. Batch Payments & Payment Gateways
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentBatchState {
    Draft,
    Posted,
    Reconciled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaymentBatch {
    pub id: String,
    pub name: String,
    pub date: String,
    pub bank_ledger_id: String,
    pub voucher_ids: Vec<String>,
    pub total_amount: Decimal,
    pub state: PaymentBatchState,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentProviderKind {
    Razorpay,
    Stripe,
    PayPal,
}

impl PaymentProviderKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Razorpay => "Razorpay",
            Self::Stripe => "Stripe",
            Self::PayPal => "PayPal",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentLinkRequest {
    pub voucher_id: String,
    pub voucher_number: String,
    pub amount: Decimal,
    pub currency: String,
    pub customer_name: String,
    pub customer_email: String,
    pub customer_phone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentLinkResult {
    pub provider: PaymentProviderKind,
    pub provider_ref: String,
    pub url: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentWebhookEvent {
    pub provider: PaymentProviderKind,
    pub provider_ref: String,
    pub voucher_id: String,
    pub paid_amount: Decimal,
    pub settled: bool,
}

pub trait PaymentProvider {
    fn kind(&self) -> PaymentProviderKind;
    fn generate_payment_link(&self, req: &PaymentLinkRequest) -> Result<PaymentLinkResult, String>;
    fn verify_webhook(
        &self,
        payload_json: &str,
        _signature: &str,
    ) -> Result<PaymentWebhookEvent, String>;
}

pub struct GatewayProvider {
    pub provider: PaymentProviderKind,
    pub merchant_id: String,
}

impl PaymentProvider for GatewayProvider {
    fn kind(&self) -> PaymentProviderKind {
        self.provider
    }

    fn generate_payment_link(&self, req: &PaymentLinkRequest) -> Result<PaymentLinkResult, String> {
        if req.amount <= Decimal::ZERO {
            return Err("Payment link amount must be positive".into());
        }
        let mut hasher = Sha256::new();
        hasher.update(req.voucher_id.as_bytes());
        hasher.update(req.amount.to_string().as_bytes());
        hasher.update(self.merchant_id.as_bytes());
        let hash = hex_prefix(&hasher.finalize(), 10);
        let url = match self.provider {
            PaymentProviderKind::Razorpay => format!("https://rzp.io/i/tc_{hash}"),
            PaymentProviderKind::Stripe => format!("https://pay.stripe.com/invoice/tc_{hash}"),
            PaymentProviderKind::PayPal => format!("https://www.paypal.com/invoice/p/#tc_{hash}"),
        };
        Ok(PaymentLinkResult {
            provider: self.provider,
            provider_ref: format!("pay_{hash}"),
            url,
            status: "created".into(),
        })
    }

    fn verify_webhook(
        &self,
        payload_json: &str,
        _signature: &str,
    ) -> Result<PaymentWebhookEvent, String> {
        let v: serde_json::Value =
            serde_json::from_str(payload_json).map_err(|e| format!("Invalid webhook JSON: {e}"))?;
        let voucher_id = v
            .get("voucher_id")
            .and_then(|x| x.as_str())
            .ok_or_else(|| "Missing voucher_id in webhook".to_string())?
            .to_string();
        let provider_ref = v
            .get("provider_ref")
            .and_then(|x| x.as_str())
            .unwrap_or("webhook_ref")
            .to_string();
        let paid_amount = v
            .get("amount")
            .and_then(|x| x.as_f64())
            .and_then(Decimal::from_f64)
            .unwrap_or(Decimal::ZERO);
        let settled = v.get("settled").and_then(|x| x.as_bool()).unwrap_or(true);
        Ok(PaymentWebhookEvent {
            provider: self.provider,
            provider_ref,
            voucher_id,
            paid_amount: round2_dec(paid_amount),
            settled,
        })
    }
}

fn hex_prefix(bytes: &[u8], n_bytes: usize) -> String {
    bytes
        .iter()
        .take(n_bytes)
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ============================================================================
// 5. Multi-Dimensional Analytic Plans
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnalyticPlanKind {
    Department,
    Project,
    Region,
    Vehicle,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyticPlan {
    pub id: String,
    pub name: String,
    pub kind: AnalyticPlanKind,
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyticAccount {
    pub id: String,
    pub plan_id: String,
    pub code: String,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyticDistributionEntry {
    pub analytic_account_id: String,
    pub pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyticDistribution {
    pub line_index: usize,
    pub entries: Vec<AnalyticDistributionEntry>,
}

impl AnalyticDistribution {
    pub fn validate_sum_100(&self) -> Result<(), String> {
        if self.entries.is_empty() {
            return Ok(());
        }
        let sum: Decimal = self.entries.iter().map(|e| e.pct).sum();
        if round2_dec(sum) != Decimal::from(100) {
            return Err(format!(
                "Analytic distribution for line {} must sum to 100%, got {}%",
                self.line_index + 1,
                sum
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyticDistributionModel {
    pub id: String,
    pub name: String,
    pub partner_id: Option<String>,
    pub item_id: Option<String>,
    pub ledger_id: Option<String>,
    pub entries: Vec<AnalyticDistributionEntry>,
}

pub fn match_analytic_model<'a>(
    models: &'a [AnalyticDistributionModel],
    partner_id: &str,
    item_id: &str,
    ledger_id: &str,
) -> Option<&'a AnalyticDistributionModel> {
    models.iter().find(|m| {
        m.partner_id.as_deref().map_or(true, |p| p == partner_id)
            && m.item_id.as_deref().map_or(true, |i| i == item_id)
            && m.ledger_id.as_deref().map_or(true, |l| l == ledger_id)
    })
}

// ============================================================================
// 6. Bank Statement Parsers & Reconciliation Models
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ParsedBankStatementLine {
    pub date: String,
    pub description: String,
    pub reference: String,
    pub withdrawal: Decimal,
    pub deposit: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReconciliationModel {
    pub id: String,
    pub name: String,
    pub match_pattern: String,
    pub amount_tolerance: Decimal,
    pub auto_ledger_id: String,
    pub auto_tax_rate: Decimal,
}

pub fn suggest_reconciliation_model<'a>(
    models: &'a [ReconciliationModel],
    description: &str,
) -> Option<&'a ReconciliationModel> {
    let lower = description.to_lowercase();
    models
        .iter()
        .find(|m| !m.match_pattern.is_empty() && lower.contains(&m.match_pattern.to_lowercase()))
}

pub fn parse_qif_statement(content: &str) -> Vec<ParsedBankStatementLine> {
    let mut rows = Vec::new();
    let mut date = String::new();
    let mut desc = String::new();
    let mut ref_no = String::new();
    let mut amt = Decimal::ZERO;
    let mut has_data = false;

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("!Type") {
            continue;
        }
        if line == "^" {
            if has_data {
                let (w, d) = if amt < Decimal::ZERO {
                    (-amt, Decimal::ZERO)
                } else {
                    (Decimal::ZERO, amt)
                };
                rows.push(ParsedBankStatementLine {
                    date: std::mem::take(&mut date),
                    description: std::mem::take(&mut desc),
                    reference: std::mem::take(&mut ref_no),
                    withdrawal: round2_dec(w),
                    deposit: round2_dec(d),
                });
                amt = Decimal::ZERO;
                has_data = false;
            }
            continue;
        }
        let (tag, val) = line.split_at(1);
        let val = val.trim();
        match tag {
            "D" => {
                date = normalize_stmt_date(val);
                has_data = true;
            }
            "T" => {
                amt = val.replace(',', "").parse::<Decimal>().unwrap_or(Decimal::ZERO);
                has_data = true;
            }
            "P" | "M" => {
                if !desc.is_empty() {
                    desc.push(' ');
                }
                desc.push_str(val);
                has_data = true;
            }
            "N" => {
                ref_no = val.to_string();
                has_data = true;
            }
            _ => {}
        }
    }
    rows
}

pub fn parse_ofx_statement(content: &str) -> Vec<ParsedBankStatementLine> {
    let mut rows = Vec::new();
    for block in content.split("<STMTTRN>").skip(1) {
        let body = block.split("</STMTTRN>").next().unwrap_or(block);
        let dt = extract_sgml_tag(body, "DTPOSTED");
        let date = if dt.len() >= 8 {
            format!("{}-{}-{}", &dt[0..4], &dt[4..6], &dt[6..8])
        } else {
            dt
        };
        let amt = extract_sgml_tag(body, "TRNAMT")
            .replace(',', "")
            .parse::<Decimal>()
            .unwrap_or(Decimal::ZERO);
        let name = extract_sgml_tag(body, "NAME");
        let memo = extract_sgml_tag(body, "MEMO");
        let fitid = extract_sgml_tag(body, "FITID");
        let desc = match (name.is_empty(), memo.is_empty()) {
            (false, false) => format!("{name} - {memo}"),
            (false, true) => name,
            (true, false) => memo,
            (true, true) => "OFX Transaction".into(),
        };
        let (w, d) = if amt < Decimal::ZERO {
            (-amt, Decimal::ZERO)
        } else {
            (Decimal::ZERO, amt)
        };
        rows.push(ParsedBankStatementLine {
            date,
            description: desc,
            reference: fitid,
            withdrawal: round2_dec(w),
            deposit: round2_dec(d),
        });
    }
    rows
}

pub fn parse_camt053_statement(content: &str) -> Vec<ParsedBankStatementLine> {
    let mut rows = Vec::new();
    for entry in content.split("<Ntry>").skip(1) {
        let body = entry.split("</Ntry>").next().unwrap_or(entry);
        let amt_str = extract_xml_text(body, "Amt");
        let amt = amt_str
            .replace(',', "")
            .parse::<Decimal>()
            .unwrap_or(Decimal::ZERO);
        let cdt_dbt = extract_xml_text(body, "CdtDbtInd");
        let date = extract_xml_text(body, "Dt");
        let ref_no = extract_xml_text(body, "AcctSvcrRef");
        let desc = extract_xml_text(body, "Ustrd");
        let (w, d) = if cdt_dbt.eq_ignore_ascii_case("DBIT") {
            (amt, Decimal::ZERO)
        } else {
            (Decimal::ZERO, amt)
        };
        rows.push(ParsedBankStatementLine {
            date,
            description: if desc.is_empty() {
                "CAMT.053 Entry".into()
            } else {
                desc
            },
            reference: ref_no,
            withdrawal: round2_dec(w),
            deposit: round2_dec(d),
        });
    }
    rows
}

pub fn parse_mt940_statement(content: &str) -> Vec<ParsedBankStatementLine> {
    let mut rows = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if let Some(rest) = line.strip_prefix(":61:") {
            if rest.len() >= 10 {
                let yy = &rest[0..2];
                let mm = &rest[2..4];
                let dd = &rest[4..6];
                let date = format!("20{yy}-{mm}-{dd}");
                let tail = &rest[6..];
                let is_debit = tail.contains('D');
                let amt_digits: String = tail
                    .chars()
                    .skip_while(|c| !c.is_ascii_digit())
                    .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
                    .collect();
                let amt = amt_digits
                    .replace(',', ".")
                    .parse::<Decimal>()
                    .unwrap_or(Decimal::ZERO);
                let mut desc = String::new();
                if i + 1 < lines.len() {
                    if let Some(d86) = lines[i + 1].trim().strip_prefix(":86:") {
                        desc = d86.trim().to_string();
                    }
                }
                let (w, d) = if is_debit {
                    (amt, Decimal::ZERO)
                } else {
                    (Decimal::ZERO, amt)
                };
                rows.push(ParsedBankStatementLine {
                    date,
                    description: if desc.is_empty() {
                        "MT940 Entry".into()
                    } else {
                        desc
                    },
                    reference: String::new(),
                    withdrawal: round2_dec(w),
                    deposit: round2_dec(d),
                });
            }
        }
        i += 1;
    }
    rows
}

fn extract_sgml_tag(body: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    if let Some(pos) = body.find(&open) {
        let after = &body[pos + open.len()..];
        let end = after
            .find('<')
            .or_else(|| after.find('\n'))
            .unwrap_or(after.len());
        after[..end].trim().to_string()
    } else {
        String::new()
    }
}

fn extract_xml_text(body: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    if let Some(start) = body.find(&open) {
        if let Some(gt) = body[start..].find('>') {
            let after = &body[start + gt + 1..];
            let close = format!("</{tag}>");
            if let Some(end) = after.find(&close) {
                return after[..end].trim().to_string();
            }
        }
    }
    String::new()
}

fn normalize_stmt_date(raw: &str) -> String {
    let cleaned = raw.trim().replace('/', "-");
    if cleaned.len() == 10 && cleaned.as_bytes()[4] == b'-' {
        return cleaned;
    }
    let parts: Vec<&str> = cleaned.split('-').collect();
    if parts.len() == 3 {
        let p0 = parts[0];
        let p1 = parts[1];
        let p2 = parts[2];
        if p2.len() == 4 {
            return format!("{p2}-{p1:0>2}-{p0:0>2}");
        }
        if p2.len() == 2 {
            return format!("20{p2}-{p0:0>2}-{p1:0>2}");
        }
    }
    cleaned
}

// ============================================================================
// 7. Fixed Assets, Deferred Schedules, Cash Flow & Loans
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DepreciationMethod {
    Linear,
    Degressive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DepreciationLine {
    pub period_date: String,
    pub amount: Decimal,
    pub accumulated: Decimal,
    pub book_value: Decimal,
    pub posted: bool,
    pub voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FixedAsset {
    pub id: String,
    pub name: String,
    pub code: String,
    pub category: String,
    pub acquisition_date: String,
    pub original_value: Decimal,
    pub salvage_value: Decimal,
    pub method: DepreciationMethod,
    pub useful_life_months: u32,
    pub asset_ledger_id: String,
    pub depreciation_ledger_id: String,
    pub expense_ledger_id: String,
    pub disposed: bool,
    pub disposal_date: Option<String>,
    pub disposal_proceeds: Decimal,
    #[serde(default)]
    pub depreciation_lines: Vec<DepreciationLine>,
}

pub fn generate_depreciation_schedule(asset: &mut FixedAsset) {
    asset.depreciation_lines.clear();
    if asset.useful_life_months == 0 || asset.original_value <= asset.salvage_value {
        return;
    }
    let depreciable = round2_dec(asset.original_value - asset.salvage_value);
    let base_date = NaiveDate::parse_from_str(&asset.acquisition_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
    let mut accumulated = Decimal::ZERO;
    let months = asset.useful_life_months;
    let rate_factor = Decimal::from(2) / Decimal::from(months.max(1));

    for idx in 0..months {
        let period = add_months_end(base_date, idx as i32);
        let remaining_dep = round2_dec(depreciable - accumulated);
        if remaining_dep <= Decimal::ZERO {
            break;
        }
        let amt = if idx + 1 == months {
            remaining_dep
        } else {
            match asset.method {
                DepreciationMethod::Linear => round2_dec(depreciable / Decimal::from(months)),
                DepreciationMethod::Degressive => {
                    let nbv = asset.original_value - accumulated;
                    round2_dec((nbv * rate_factor).min(remaining_dep))
                }
            }
        };
        accumulated = round2_dec(accumulated + amt);
        let bv = round2_dec(asset.original_value - accumulated);
        asset.depreciation_lines.push(DepreciationLine {
            period_date: period.format("%Y-%m-%d").to_string(),
            amount: amt,
            accumulated,
            book_value: bv,
            posted: false,
            voucher_id: None,
        });
    }
}

pub fn compute_disposal_gain_loss(asset: &FixedAsset) -> Decimal {
    let posted_acc: Decimal = asset
        .depreciation_lines
        .iter()
        .filter(|l| l.posted)
        .map(|l| l.amount)
        .sum();
    let nbv = round2_dec(asset.original_value - posted_acc);
    round2_dec(asset.disposal_proceeds - nbv)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeferredKind {
    Revenue,
    Expense,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeferredLine {
    pub period_date: String,
    pub amount: Decimal,
    pub posted: bool,
    pub voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeferredSchedule {
    pub id: String,
    pub name: String,
    pub kind: DeferredKind,
    pub start_date: String,
    pub months: u32,
    pub total_amount: Decimal,
    pub deferred_ledger_id: String,
    pub recognition_ledger_id: String,
    pub source_voucher_id: Option<String>,
    #[serde(default)]
    pub lines: Vec<DeferredLine>,
}

pub fn generate_deferred_schedule(sched: &mut DeferredSchedule) {
    sched.lines.clear();
    if sched.months == 0 || sched.total_amount <= Decimal::ZERO {
        return;
    }
    let base_date = NaiveDate::parse_from_str(&sched.start_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
    let mut remaining = round2_dec(sched.total_amount);
    for idx in 0..sched.months {
        let amt = if idx + 1 == sched.months {
            remaining
        } else {
            round2_dec(sched.total_amount / Decimal::from(sched.months))
        };
        remaining = round2_dec((remaining - amt).max(Decimal::ZERO));
        let dt = add_months_end(base_date, idx as i32);
        sched.lines.push(DeferredLine {
            period_date: dt.format("%Y-%m-%d").to_string(),
            amount: amt,
            posted: false,
            voucher_id: None,
        });
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CashFlowMethod {
    Indirect,
    Direct,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CashFlowLine {
    pub label: String,
    pub amount: Decimal,
    pub voucher_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CashFlowStatement {
    pub from_date: String,
    pub to_date: String,
    pub method: CashFlowMethod,
    pub operating_lines: Vec<CashFlowLine>,
    pub operating_total: Decimal,
    pub investing_lines: Vec<CashFlowLine>,
    pub investing_total: Decimal,
    pub financing_lines: Vec<CashFlowLine>,
    pub financing_total: Decimal,
    pub net_change: Decimal,
    pub opening_cash: Decimal,
    pub closing_cash: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LoanLine {
    pub installment_no: u32,
    pub due_date: String,
    pub emi: Decimal,
    pub principal: Decimal,
    pub interest: Decimal,
    pub closing_balance: Decimal,
    pub posted: bool,
    pub voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LoanRecord {
    pub id: String,
    pub name: String,
    pub lender: String,
    pub start_date: String,
    pub principal: Decimal,
    pub annual_rate_pct: Decimal,
    pub tenure_months: u32,
    pub loan_ledger_id: String,
    pub interest_ledger_id: String,
    pub bank_ledger_id: String,
    #[serde(default)]
    pub schedule: Vec<LoanLine>,
}

pub fn generate_loan_schedule(loan: &mut LoanRecord) {
    loan.schedule.clear();
    if loan.tenure_months == 0 || loan.principal <= Decimal::ZERO {
        return;
    }
    let base_date = NaiveDate::parse_from_str(&loan.start_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
    let n = loan.tenure_months;
    let monthly_rate = loan.annual_rate_pct / Decimal::from(1200);
    let emi_dec = if monthly_rate <= Decimal::ZERO {
        round2_dec(loan.principal / Decimal::from(n))
    } else {
        // Compute (1 + r)^n with exact Decimal arithmetic (no f64).
        let one_plus_r = Decimal::ONE + monthly_rate;
        let mut factor = Decimal::ONE;
        let mut base = one_plus_r;
        let mut exp = n;
        while exp > 0 {
            if exp & 1 == 1 {
                factor = (factor * base).round_dp(12);
            }
            exp >>= 1;
            if exp > 0 {
                base = (base * base).round_dp(12);
            }
        }
        let denom = factor - Decimal::ONE;
        if denom <= Decimal::ZERO {
            round2_dec(loan.principal / Decimal::from(n))
        } else {
            round2_dec(loan.principal * monthly_rate * factor / denom)
        }
    };
    let mut balance = round2_dec(loan.principal);

    for idx in 1..=n {
        let interest = round2_dec(balance * monthly_rate);
        let principal_part = if idx == n {
            balance
        } else {
            round2_dec((emi_dec - interest).min(balance).max(Decimal::ZERO))
        };
        let actual_emi = round2_dec(principal_part + interest);
        balance = round2_dec((balance - principal_part).max(Decimal::ZERO));
        let due_date = add_months_end(base_date, (idx - 1) as i32);
        loan.schedule.push(LoanLine {
            installment_no: idx,
            due_date: due_date.format("%Y-%m-%d").to_string(),
            emi: actual_emi,
            principal: principal_part,
            interest,
            closing_balance: balance,
            posted: false,
            voucher_id: None,
        });
    }
}

fn add_months_end(base: NaiveDate, add_months: i32) -> NaiveDate {
    let total_m = (base.year() * 12 + (base.month() as i32 - 1)) + add_months;
    let y = total_m.div_euclid(12);
    let m = (total_m.rem_euclid(12) + 1) as u32;
    let next_m = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(y, m + 1, 1)
    };
    next_m.and_then(|d| d.pred_opt()).unwrap_or(base)
}

// ============================================================================
// 8. India Localization (l10n_in_*)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GspConfig {
    pub sandbox: bool,
    pub base_url: String,
    pub client_id: String,
    pub client_secret_enc: String,
    pub username: String,
    pub gstin: String,
}

impl Default for GspConfig {
    fn default() -> Self {
        Self {
            sandbox: true,
            base_url: "https://einv-apisandbox.nic.in".into(),
            client_id: String::new(),
            client_secret_enc: String::new(),
            username: String::new(),
            gstin: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gstr2bRecord {
    pub id: String,
    pub supplier_gstin: String,
    pub supplier_name: String,
    pub invoice_no: String,
    pub invoice_date: String,
    pub taxable_value: Decimal,
    pub cgst: Decimal,
    pub sgst: Decimal,
    pub igst: Decimal,
    pub itc_eligible: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Gstr2bMatchStatus {
    Matched,
    ValueMismatch,
    MissingInBooks,
    MissingIn2B,
}

impl Gstr2bMatchStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Matched => "Matched",
            Self::ValueMismatch => "Value Mismatch",
            Self::MissingInBooks => "Missing in Books",
            Self::MissingIn2B => "Missing in 2B",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gstr2bMatchRow {
    pub supplier_gstin: String,
    pub supplier_name: String,
    pub invoice_no: String,
    pub invoice_date: String,
    pub portal_taxable: Decimal,
    pub portal_tax: Decimal,
    pub books_taxable: Decimal,
    pub books_tax: Decimal,
    pub status: Gstr2bMatchStatus,
    pub matched_voucher_id: Option<String>,
    pub itc_accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BillOfEntryLine {
    pub item_id: String,
    pub item_name: String,
    pub hsn: String,
    pub assessable_value: Decimal,
    pub bcd_rate: Decimal,
    pub bcd_amount: Decimal,
    pub sws_amount: Decimal,
    pub igst_rate: Decimal,
    pub igst_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BillOfEntry {
    pub id: String,
    pub boe_number: String,
    pub boe_date: String,
    pub port_code: String,
    pub supplier_name: String,
    pub assessable_value: Decimal,
    pub bcd_amount: Decimal,
    pub sws_amount: Decimal,
    pub igst_amount: Decimal,
    pub total_customs_duty: Decimal,
    pub landed_cost_linked: bool,
    #[serde(default)]
    pub items: Vec<BillOfEntryLine>,
}

impl BillOfEntry {
    pub fn recompute_totals(&mut self) {
        let hundred = Decimal::from(100);
        let ten = Decimal::from(10);
        if self.items.is_empty() {
            self.sws_amount = round2_dec(self.bcd_amount * ten / hundred);
            self.total_customs_duty =
                round2_dec(self.bcd_amount + self.sws_amount + self.igst_amount);
            return;
        }
        let mut av = Decimal::ZERO;
        let mut bcd = Decimal::ZERO;
        let mut sws = Decimal::ZERO;
        let mut igst = Decimal::ZERO;
        for line in &mut self.items {
            line.bcd_amount = round2_dec(line.assessable_value * line.bcd_rate / hundred);
            line.sws_amount = round2_dec(line.bcd_amount * ten / hundred);
            let igst_base = line.assessable_value + line.bcd_amount + line.sws_amount;
            line.igst_amount = round2_dec(igst_base * line.igst_rate / hundred);
            av += line.assessable_value;
            bcd += line.bcd_amount;
            sws += line.sws_amount;
            igst += line.igst_amount;
        }
        self.assessable_value = round2_dec(av);
        self.bcd_amount = round2_dec(bcd);
        self.sws_amount = round2_dec(sws);
        self.igst_amount = round2_dec(igst);
        self.total_customs_duty = round2_dec(bcd + sws + igst);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gstr4Summary {
    pub financial_year: String,
    pub outward_turnover: Decimal,
    pub composition_tax_rate: Decimal,
    pub composition_tax_payable: Decimal,
    pub inward_rcm_tax: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cmp08Summary {
    pub quarter: String,
    pub outward_supplies: Decimal,
    pub tax_payable: Decimal,
    pub rcm_payable: Decimal,
    pub total_payable: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gstr9Summary {
    pub financial_year: String,
    pub table4_outward_taxable: Decimal,
    pub table4_total_tax: Decimal,
    pub table6_itc_claimed: Decimal,
    pub table9_tax_paid: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EInvoicePayload {
    pub version: String,
    pub supplier_gstin: String,
    pub recipient_gstin: String,
    pub doc_no: String,
    pub doc_date: String,
    pub taxable_value: Decimal,
    pub total_tax: Decimal,
    pub grand_total: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IrnResponse {
    pub irn: String,
    pub ack_no: String,
    pub ack_date: String,
    pub signed_qr_code: String,
    pub cancelled: bool,
}

pub trait IrpClient {
    fn generate_irn(&self, config: &GspConfig, payload: &EInvoicePayload) -> Result<IrnResponse, String>;
    fn cancel_irn(&self, config: &GspConfig, irn: &str, reason: &str) -> Result<(), String>;
}

pub struct SandboxIrpClient;

impl IrpClient for SandboxIrpClient {
    fn generate_irn(&self, config: &GspConfig, payload: &EInvoicePayload) -> Result<IrnResponse, String> {
        if config.gstin.trim().is_empty() || payload.doc_no.trim().is_empty() {
            return Err("Missing GSTIN or document number for IRP e-Invoice".into());
        }
        let irn = format!("IRN-{}-{}", payload.supplier_gstin, payload.doc_no.replace('/', ""));
        Ok(IrnResponse {
            irn: irn.clone(),
            ack_no: "112600001234567".into(),
            ack_date: payload.doc_date.clone(),
            signed_qr_code: format!("QR:{}:{}", irn, payload.grand_total),
            cancelled: false,
        })
    }

    fn cancel_irn(&self, _config: &GspConfig, irn: &str, reason: &str) -> Result<(), String> {
        if irn.trim().is_empty() || reason.trim().is_empty() {
            return Err("IRN and cancellation reason are required".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EwayBillPartAB {
    pub doc_no: String,
    pub doc_date: String,
    pub from_gstin: String,
    pub to_gstin: String,
    pub vehicle_no: String,
    pub transporter_id: String,
    pub distance_km: u32,
    pub total_value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EwayBillResponse {
    pub ewb_no: String,
    pub valid_upto: String,
}

pub trait EwayBillClient {
    fn generate_eway_bill(&self, config: &GspConfig, req: &EwayBillPartAB) -> Result<EwayBillResponse, String>;
}

pub struct SandboxEwayBillClient;

impl EwayBillClient for SandboxEwayBillClient {
    fn generate_eway_bill(&self, _config: &GspConfig, req: &EwayBillPartAB) -> Result<EwayBillResponse, String> {
        if req.vehicle_no.trim().is_empty() && req.transporter_id.trim().is_empty() {
            return Err("Vehicle number or transporter ID required for Part-B".into());
        }
        Ok(EwayBillResponse {
            ewb_no: format!("EWB-{}", req.doc_no.replace('/', "")),
            valid_upto: req.doc_date.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BooksPurchaseDoc {
    pub voucher_id: String,
    pub supplier_gstin: String,
    pub supplier_name: String,
    pub invoice_no: String,
    pub invoice_date: String,
    pub taxable_value: Decimal,
    pub total_tax: Decimal,
}

pub struct Gstr2bMatcher;

impl Gstr2bMatcher {
    fn normalize_inv(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .flat_map(|c| c.to_uppercase())
            .collect()
    }

    pub fn reconcile(
        portal: &[Gstr2bRecord],
        books: &[BooksPurchaseDoc],
        tolerance: Decimal,
    ) -> Vec<Gstr2bMatchRow> {
        let mut rows = Vec::new();
        let mut matched_books = vec![false; books.len()];
        for p in portal {
            let p_tax = round2_dec(p.cgst + p.sgst + p.igst);
            let p_inv = Self::normalize_inv(&p.invoice_no);
            let mut found_idx = None;
            for (idx, b) in books.iter().enumerate() {
                if !matched_books[idx]
                    && b.supplier_gstin.eq_ignore_ascii_case(&p.supplier_gstin)
                    && Self::normalize_inv(&b.invoice_no) == p_inv
                {
                    found_idx = Some(idx);
                    break;
                }
            }
            if let Some(idx) = found_idx {
                matched_books[idx] = true;
                let b = &books[idx];
                let diff = (p.taxable_value - b.taxable_value).abs();
                let status = if diff <= tolerance {
                    Gstr2bMatchStatus::Matched
                } else {
                    Gstr2bMatchStatus::ValueMismatch
                };
                rows.push(Gstr2bMatchRow {
                    supplier_gstin: p.supplier_gstin.clone(),
                    supplier_name: p.supplier_name.clone(),
                    invoice_no: p.invoice_no.clone(),
                    invoice_date: p.invoice_date.clone(),
                    portal_taxable: p.taxable_value,
                    portal_tax: p_tax,
                    books_taxable: b.taxable_value,
                    books_tax: b.total_tax,
                    status,
                    matched_voucher_id: Some(b.voucher_id.clone()),
                    itc_accepted: status == Gstr2bMatchStatus::Matched && p.itc_eligible,
                });
            } else {
                rows.push(Gstr2bMatchRow {
                    supplier_gstin: p.supplier_gstin.clone(),
                    supplier_name: p.supplier_name.clone(),
                    invoice_no: p.invoice_no.clone(),
                    invoice_date: p.invoice_date.clone(),
                    portal_taxable: p.taxable_value,
                    portal_tax: p_tax,
                    books_taxable: Decimal::ZERO,
                    books_tax: Decimal::ZERO,
                    status: Gstr2bMatchStatus::MissingInBooks,
                    matched_voucher_id: None,
                    itc_accepted: false,
                });
            }
        }
        for (idx, b) in books.iter().enumerate() {
            if !matched_books[idx] {
                rows.push(Gstr2bMatchRow {
                    supplier_gstin: b.supplier_gstin.clone(),
                    supplier_name: b.supplier_name.clone(),
                    invoice_no: b.invoice_no.clone(),
                    invoice_date: b.invoice_date.clone(),
                    portal_taxable: Decimal::ZERO,
                    portal_tax: Decimal::ZERO,
                    books_taxable: b.taxable_value,
                    books_tax: b.total_tax,
                    status: Gstr2bMatchStatus::MissingIn2B,
                    matched_voucher_id: Some(b.voucher_id.clone()),
                    itc_accepted: false,
                });
            }
        }
        rows
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RcmSelfInvoice {
    pub self_invoice_no: String,
    pub date: String,
    pub supplier_name: String,
    pub taxable_value: Decimal,
    pub gst_rate: Decimal,
    pub rcm_input_itc: Decimal,
    pub rcm_output_liability: Decimal,
}

pub fn generate_rcm_self_invoice(
    self_invoice_no: &str,
    date: &str,
    supplier_name: &str,
    taxable_value: Decimal,
    gst_rate: Decimal,
) -> RcmSelfInvoice {
    let tax = round2_dec(taxable_value * gst_rate / Decimal::from(100));
    RcmSelfInvoice {
        self_invoice_no: self_invoice_no.to_string(),
        date: date.to_string(),
        supplier_name: supplier_name.to_string(),
        taxable_value: round2_dec(taxable_value),
        gst_rate,
        rcm_input_itc: tax,
        rcm_output_liability: tax,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(v: i64) -> Decimal {
        Decimal::from(v)
    }

    #[test]
    fn test_installments_and_lock_dates() {
        let term = PaymentTerm {
            id: "pt_30".into(),
            name: "30/70 Net 30".into(),
            lines: vec![
                PaymentTermLine {
                    value_kind: PaymentTermValueKind::Percent,
                    value: d(30),
                    days: 0,
                    end_of_month: false,
                    early_discount_pct: d(2),
                    early_discount_days: 7,
                },
                PaymentTermLine {
                    value_kind: PaymentTermValueKind::Balance,
                    value: Decimal::ZERO,
                    days: 30,
                    end_of_month: false,
                    early_discount_pct: Decimal::ZERO,
                    early_discount_days: 0,
                },
            ],
        };
        let inst = compute_installments(&term, "2026-04-01", d(1000));
        assert_eq!(inst.len(), 2);
        assert_eq!(inst[0].amount, d(300));
        assert_eq!(inst[0].early_discount_amount, d(6));
        assert_eq!(inst[1].amount, d(700));
        assert_eq!(inst[1].date, "2026-05-01");

        assert!(check_lock_dates(Some("2026-03-31"), None, None, "2026-03-31", true, true).is_err());
        assert!(check_lock_dates(Some("2026-03-31"), None, None, "2026-04-01", true, true).is_ok());
    }

    #[test]
    fn test_depreciation_loan_and_boe() {
        let mut asset = FixedAsset {
            id: "fa1".into(),
            name: "CNC Machine".into(),
            code: "FA-001".into(),
            category: "Plant & Machinery".into(),
            acquisition_date: "2026-04-01".into(),
            original_value: d(120000),
            salvage_value: d(0),
            method: DepreciationMethod::Linear,
            useful_life_months: 12,
            asset_ledger_id: "l_fa".into(),
            depreciation_ledger_id: "l_dep".into(),
            expense_ledger_id: "l_exp".into(),
            disposed: false,
            disposal_date: None,
            disposal_proceeds: Decimal::ZERO,
            depreciation_lines: vec![],
        };
        generate_depreciation_schedule(&mut asset);
        assert_eq!(asset.depreciation_lines.len(), 12);
        assert_eq!(asset.depreciation_lines.last().unwrap().book_value, d(0));

        let mut loan = LoanRecord {
            id: "ln1".into(),
            name: "Term Loan".into(),
            lender: "SBI".into(),
            start_date: "2026-04-01".into(),
            principal: d(100000),
            annual_rate_pct: d(12),
            tenure_months: 12,
            loan_ledger_id: "l_loan".into(),
            interest_ledger_id: "l_int".into(),
            bank_ledger_id: "l_bank".into(),
            schedule: vec![],
        };
        generate_loan_schedule(&mut loan);
        assert_eq!(loan.schedule.len(), 12);
        assert_eq!(loan.schedule.last().unwrap().closing_balance, d(0));

        let mut boe = BillOfEntry {
            id: "boe1".into(),
            boe_number: "BOE-991".into(),
            boe_date: "2026-04-10".into(),
            port_code: "INNSA1".into(),
            supplier_name: "Shenzhen Tech".into(),
            assessable_value: Decimal::ZERO,
            bcd_amount: Decimal::ZERO,
            sws_amount: Decimal::ZERO,
            igst_amount: Decimal::ZERO,
            total_customs_duty: Decimal::ZERO,
            landed_cost_linked: false,
            items: vec![BillOfEntryLine {
                item_id: "it1".into(),
                item_name: "PCB".into(),
                hsn: "8534".into(),
                assessable_value: d(100000),
                bcd_rate: d(10),
                bcd_amount: Decimal::ZERO,
                sws_amount: Decimal::ZERO,
                igst_rate: d(18),
                igst_amount: Decimal::ZERO,
            }],
        };
        boe.recompute_totals();
        assert_eq!(boe.bcd_amount, d(10000));
        assert_eq!(boe.sws_amount, d(1000));
        assert_eq!(boe.igst_amount, d(19980));
    }

    #[test]
    fn test_gstr2b_four_buckets_irp_and_rcm() {
        let portal = vec![
            Gstr2bRecord {
                id: "1".into(),
                supplier_gstin: "27ABCDE1234F1Z5".into(),
                supplier_name: "Alpha".into(),
                invoice_no: "INV-001".into(),
                invoice_date: "2026-11-01".into(),
                taxable_value: d(1000),
                cgst: d(90),
                sgst: d(90),
                igst: d(0),
                itc_eligible: true,
            },
            Gstr2bRecord {
                id: "2".into(),
                supplier_gstin: "27ABCDE1234F1Z5".into(),
                supplier_name: "Alpha".into(),
                invoice_no: "INV-002".into(),
                invoice_date: "2026-11-02".into(),
                taxable_value: d(2000),
                cgst: d(180),
                sgst: d(180),
                igst: d(0),
                itc_eligible: true,
            },
            Gstr2bRecord {
                id: "3".into(),
                supplier_gstin: "27ABCDE1234F1Z5".into(),
                supplier_name: "Alpha".into(),
                invoice_no: "INV-003".into(),
                invoice_date: "2026-11-03".into(),
                taxable_value: d(500),
                cgst: d(45),
                sgst: d(45),
                igst: d(0),
                itc_eligible: true,
            },
        ];
        let books = vec![
            BooksPurchaseDoc {
                voucher_id: "v1".into(),
                supplier_gstin: "27ABCDE1234F1Z5".into(),
                supplier_name: "Alpha".into(),
                invoice_no: "INV/001".into(),
                invoice_date: "2026-11-01".into(),
                taxable_value: d(1000),
                total_tax: d(180),
            },
            BooksPurchaseDoc {
                voucher_id: "v2".into(),
                supplier_gstin: "27ABCDE1234F1Z5".into(),
                supplier_name: "Alpha".into(),
                invoice_no: "INV-002".into(),
                invoice_date: "2026-11-02".into(),
                taxable_value: d(1900),
                total_tax: d(342),
            },
            BooksPurchaseDoc {
                voucher_id: "v4".into(),
                supplier_gstin: "29ZZZZZ9999Z1Z9".into(),
                supplier_name: "Beta".into(),
                invoice_no: "B-004".into(),
                invoice_date: "2026-11-04".into(),
                taxable_value: d(800),
                total_tax: d(144),
            },
        ];
        let rows = Gstr2bMatcher::reconcile(&portal, &books, Decimal::ONE);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].status, Gstr2bMatchStatus::Matched);
        assert_eq!(rows[1].status, Gstr2bMatchStatus::ValueMismatch);
        assert_eq!(rows[2].status, Gstr2bMatchStatus::MissingInBooks);
        assert_eq!(rows[3].status, Gstr2bMatchStatus::MissingIn2B);

        let rcm = generate_rcm_self_invoice("RCM/001", "2026-11-05", "GTA Carrier", d(10000), d(5));
        assert_eq!(rcm.rcm_input_itc, d(500));
        assert_eq!(rcm.rcm_output_liability, d(500));

        let mut cfg = GspConfig::default();
        cfg.gstin = "27AABCU9603R1ZM".into();
        let irn = SandboxIrpClient
            .generate_irn(
                &cfg,
                &EInvoicePayload {
                    version: "1.1".into(),
                    supplier_gstin: cfg.gstin.clone(),
                    recipient_gstin: "27ABCDE1234F1Z5".into(),
                    doc_no: "INV/001".into(),
                    doc_date: "2026-11-01".into(),
                    taxable_value: d(1000),
                    total_tax: d(180),
                    grand_total: d(1180),
                },
            )
            .unwrap();
        assert!(irn.irn.starts_with("IRN-"));
    }
}
