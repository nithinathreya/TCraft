//! Core ERP Platform Types, RBAC, Sequences, Cron, Attachments, Chatter, Partners, Products & Domain Events.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessDenied {
    pub role: String,
    pub model: String,
    pub action: String,
}

impl std::fmt::Display for AccessDenied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "AccessDenied: role '{}' cannot '{}' on model '{}'",
            self.role, self.action, self.model
        )
    }
}

impl std::error::Error for AccessDenied {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErpError {
    AccessDenied(AccessDenied),
    IncompatibleUom { from: String, to: String },
    CircularBom { bom_id: String },
    LockDateViolation { doc_date: String, lock_date: String },
    ValidationError(String),
    NotFound(String),
}

impl std::fmt::Display for ErpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AccessDenied(a) => write!(f, "{}", a),
            Self::IncompatibleUom { from, to } => {
                write!(f, "Incompatible UoM conversion: '{}' -> '{}'", from, to)
            }
            Self::CircularBom { bom_id } => {
                write!(f, "Circular BoM reference detected involving '{}'", bom_id)
            }
            Self::LockDateViolation {
                doc_date,
                lock_date,
            } => write!(
                f,
                "Document date {} is on or before lock date {}",
                doc_date, lock_date
            ),
            Self::ValidationError(msg) => write!(f, "ValidationError: {}", msg),
            Self::NotFound(msg) => write!(f, "NotFound: {}", msg),
        }
    }
}

impl std::error::Error for ErpError {}

/// Compute HMAC-SHA256 using RFC 2104 over arbitrary key and message.
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k_pad = [0u8; 64];
    if key.len() > 64 {
        let mut h = Sha256::new();
        h.update(key);
        k_pad[..32].copy_from_slice(&h.finalize());
    } else {
        k_pad[..key.len()].copy_from_slice(key);
    }
    let mut i_key_pad = [0x36u8; 64];
    let mut o_key_pad = [0x5cu8; 64];
    for i in 0..64 {
        i_key_pad[i] ^= k_pad[i];
        o_key_pad[i] ^= k_pad[i];
    }
    let mut inner = Sha256::new();
    inner.update(&i_key_pad);
    inner.update(msg);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&o_key_pad);
    outer.update(&inner_hash);
    let out = outer.finalize();
    let mut res = [0u8; 32];
    res.copy_from_slice(&out);
    res
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserMfa {
    pub user_id: String,
    pub totp_secret_enc: Vec<u8>,
    pub mfa_enabled: bool,
    pub recovery_codes_json: String,
}

/// Generate a 6-digit TOTP code for a 30-second time step using HMAC-SHA256 dynamic truncation.
pub fn generate_totp_code(secret: &[u8], unix_secs: u64) -> String {
    let step = unix_secs / 30;
    let mac = hmac_sha256(secret, &step.to_be_bytes());
    let offset = (mac[31] & 0x0f) as usize;
    let bin = ((mac[offset] as u32 & 0x7f) << 24)
        | ((mac[offset + 1] as u32) << 16)
        | ((mac[offset + 2] as u32) << 8)
        | (mac[offset + 3] as u32);
    format!("{:06}", bin % 1_000_000)
}

/// Validate a 6-digit TOTP code within +/- `window_steps` (typically 1 = +/- 30s).
pub fn verify_totp_code(secret: &[u8], code: &str, unix_secs: u64, window_steps: u64) -> bool {
    let trimmed = code.trim();
    if trimmed.len() != 6 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let step = unix_secs / 30;
    let start = step.saturating_sub(window_steps);
    let end = step.saturating_add(window_steps);
    (start..=end).any(|s| generate_totp_code(secret, s * 30) == trimmed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DomainEvent {
    QuotationConfirmed { quotation_id: String, number: String },
    PickingValidated { picking_id: String, reference: String },
    VendorBillPosted { bill_id: String, vendor_id: String, total: Decimal },
    ManufacturingOrderDone { mo_id: String, product_id: String, qty: Decimal },
    TimesheetApproved { entry_id: String, employee_id: String, hours: Decimal },
    CampaignDispatched { campaign_id: String, channel: String, recipients: usize },
    ActivityScheduled { entity_type: String, entity_id: String, summary: String },
    ChatterPosted { entity_type: String, entity_id: String, author: String },
}

#[derive(Debug, Default)]
pub struct DomainEventBus {
    pending_after_commit: VecDeque<DomainEvent>,
}

impl DomainEventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue(&mut self, ev: DomainEvent) {
        self.pending_after_commit.push_back(ev);
    }

    pub fn drain_committed(&mut self) -> Vec<DomainEvent> {
        self.pending_after_commit.drain(..).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionAction {
    Read,
    Create,
    Write,
    Delete,
    Post,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPermission {
    pub id: String,
    pub role: String,
    pub model: String,
    pub can_read: bool,
    pub can_create: bool,
    pub can_write: bool,
    pub can_delete: bool,
    pub can_post: bool,
}

impl ModelPermission {
    pub fn allows(&self, action: PermissionAction) -> bool {
        match action {
            PermissionAction::Read => self.can_read,
            PermissionAction::Create => self.can_create,
            PermissionAction::Write => self.can_write,
            PermissionAction::Delete => self.can_delete,
            PermissionAction::Post => self.can_post,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecordScope {
    Company,
    Branch,
    Team,
    Owner,
}

impl RecordScope {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Company => "Company",
            Self::Branch => "Branch",
            Self::Team => "Team",
            Self::Owner => "Owner",
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::Company, Self::Branch, Self::Team, Self::Owner]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordRule {
    pub id: String,
    pub name: String,
    pub model: String,
    pub scope: RecordScope,
}

pub fn check_model_permission(
    permissions: &[ModelPermission],
    role: &str,
    model: &str,
    action: PermissionAction,
) -> Result<(), AccessDenied> {
    if role.eq_ignore_ascii_case("Admin") || role.eq_ignore_ascii_case("Administrator") {
        return Ok(());
    }
    if let Some(p) = permissions
        .iter()
        .find(|p| p.role.eq_ignore_ascii_case(role) && p.model.eq_ignore_ascii_case(model))
    {
        if p.allows(action) {
            return Ok(());
        }
        return Err(AccessDenied {
            role: role.to_string(),
            model: model.to_string(),
            action: format!("{:?}", action),
        });
    }
    Ok(())
}

/// Authorize a user role against model permissions AND record-level scope rules.
#[allow(clippy::too_many_arguments)]
pub fn authorize(
    permissions: &[ModelPermission],
    rules: &[RecordRule],
    role: &str,
    model: &str,
    action: PermissionAction,
    record_owner: Option<&str>,
    current_user: Option<&str>,
    record_branch: Option<&str>,
    current_branch: Option<&str>,
) -> Result<(), ErpError> {
    check_model_permission(permissions, role, model, action).map_err(ErpError::AccessDenied)?;
    if role.eq_ignore_ascii_case("Admin") || role.eq_ignore_ascii_case("Administrator") {
        return Ok(());
    }
    if let Some(rule) = rules.iter().find(|r| r.model.eq_ignore_ascii_case(model)) {
        match rule.scope {
            RecordScope::Company => {}
            RecordScope::Branch => {
                if let (Some(rb), Some(cb)) = (record_branch, current_branch) {
                    if !rb.eq_ignore_ascii_case(cb) {
                        return Err(ErpError::AccessDenied(AccessDenied {
                            role: role.to_string(),
                            model: model.to_string(),
                            action: format!("{:?} (Branch scope)", action),
                        }));
                    }
                }
            }
            RecordScope::Owner | RecordScope::Team => {
                if let (Some(ro), Some(cu)) = (record_owner, current_user) {
                    if !ro.eq_ignore_ascii_case(cu) {
                        return Err(ErpError::AccessDenied(AccessDenied {
                            role: role.to_string(),
                            model: model.to_string(),
                            action: format!("{:?} ({:?} scope)", action, rule.scope),
                        }));
                    }
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SequenceResetPolicy {
    #[default]
    Never,
    FiscalYear,
    Monthly,
}

impl SequenceResetPolicy {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Never => "Never",
            Self::FiscalYear => "Fiscal Year",
            Self::Monthly => "Monthly",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSequence {
    pub id: String,
    pub code: String,
    pub name: String,
    pub prefix: String,
    pub suffix: String,
    pub padding: u8,
    pub next_number: u64,
    pub reset_policy: SequenceResetPolicy,
    pub gapless: bool,
}

/// Compute period reset key for Indian Fiscal Year (April-March) or Monthly sequences.
pub fn compute_period_key(doc_date: &str, policy: SequenceResetPolicy) -> String {
    match policy {
        SequenceResetPolicy::Never => String::new(),
        SequenceResetPolicy::Monthly => doc_date.get(..7).unwrap_or(doc_date).to_string(),
        SequenceResetPolicy::FiscalYear => {
            let year: i32 = doc_date.get(..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
            let month: u32 = doc_date.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(4);
            let fy_start = if month >= 4 { year } else { year - 1 };
            let fy_end_short = (fy_start + 1) % 100;
            format!("FY{}-{:02}", fy_start, fy_end_short)
        }
    }
}

impl DocumentSequence {
    pub fn format_next(&mut self) -> String {
        let num = self.next_number;
        self.next_number += 1;
        let width = self.padding.max(1) as usize;
        format!("{}{:0width$}{}", self.prefix, num, self.suffix, width = width)
    }

    /// Advance the sequence with automatic period reset when `reset_policy` rolls over.
    pub fn next_number_for_date(&mut self, doc_date: &str, last_reset_key: &mut String) -> String {
        let period_key = compute_period_key(doc_date, self.reset_policy);
        if self.reset_policy != SequenceResetPolicy::Never && period_key != *last_reset_key {
            self.next_number = 1;
            *last_reset_key = period_key;
        }
        self.format_next()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJob {
    pub id: String,
    pub name: String,
    pub job_type: String,
    pub cron_expr: String,
    pub enabled: bool,
    pub last_run_at: Option<String>,
    pub next_run_at: Option<String>,
    pub last_status: String,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub filename: String,
    pub mime_type: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub storage_path: String,
    pub uploaded_by: String,
    pub created_at: String,
}

impl Attachment {
    pub fn compute_sha256(bytes: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        format!("{:x}", hasher.finalize())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatterKind {
    Note,
    Email,
    SystemDiff,
}

impl ChatterKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Note => "Internal Note",
            Self::Email => "Email",
            Self::SystemDiff => "Audit Diff",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatterMessage {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub kind: ChatterKind,
    pub author: String,
    pub body: String,
    pub field_diffs_json: String,
    pub created_at: String,
}

/// Compute changed top-level JSON fields between `old_json` and `new_json` and emit a `SystemDiff` chatter entry.
pub fn record_diff(
    entity_type: &str,
    entity_id: &str,
    old_json: &serde_json::Value,
    new_json: &serde_json::Value,
    actor: &str,
    timestamp: &str,
) -> Option<ChatterMessage> {
    let old_obj = old_json.as_object()?;
    let new_obj = new_json.as_object()?;
    let mut diffs = Vec::new();
    for (k, new_val) in new_obj {
        let old_val = old_obj.get(k);
        if old_val != Some(new_val) {
            diffs.push(serde_json::json!({
                "field": k,
                "old": old_val.cloned().unwrap_or(serde_json::Value::Null),
                "new": new_val,
            }));
        }
    }
    if diffs.is_empty() {
        return None;
    }
    let changed_names: Vec<String> = diffs
        .iter()
        .filter_map(|d| d.get("field").and_then(|v| v.as_str()).map(str::to_string))
        .collect();
    Some(ChatterMessage {
        id: format!("diff_{}_{}", entity_id, timestamp),
        entity_type: entity_type.to_string(),
        entity_id: entity_id.to_string(),
        kind: ChatterKind::SystemDiff,
        author: actor.to_string(),
        body: format!("Updated fields: {}", changed_names.join(", ")),
        field_diffs_json: serde_json::to_string(&diffs).unwrap_or_else(|_| "[]".to_string()),
        created_at: timestamp.to_string(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityType {
    Call,
    Email,
    Meeting,
    Todo,
}

impl ActivityType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Call => "Call",
            Self::Email => "Email",
            Self::Meeting => "Meeting",
            Self::Todo => "To-Do",
        }
    }
    pub fn all() -> &'static [Self] {
        &[Self::Call, Self::Email, Self::Meeting, Self::Todo]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityState {
    Planned,
    Today,
    Overdue,
    Done,
}

impl ActivityState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::Today => "Today",
            Self::Overdue => "Overdue",
            Self::Done => "Done",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledActivity {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub activity_type: ActivityType,
    pub summary: String,
    pub due_date: String,
    pub assignee_id: String,
    pub state: ActivityState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailTemplate {
    pub id: String,
    pub code: String,
    pub name: String,
    pub model: String,
    pub subject_tpl: String,
    pub body_html_tpl: String,
    pub body_text_tpl: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartnerType {
    Individual,
    Company,
}

impl PartnerType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Individual => "Individual",
            Self::Company => "Company",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartnerAddress {
    pub id: String,
    pub label: String,
    pub line1: String,
    pub city: String,
    pub state: String,
    pub state_code: String,
    pub pin_code: String,
    pub country: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partner {
    pub id: String,
    pub partner_type: PartnerType,
    pub parent_id: Option<String>,
    pub name: String,
    pub legal_name: String,
    pub gstin: String,
    pub pan: String,
    pub email: String,
    pub phone: String,
    pub mobile: String,
    pub addresses: Vec<PartnerAddress>,
    pub tags: Vec<String>,
    pub is_customer: bool,
    pub is_vendor: bool,
    pub is_employee: bool,
    pub credit_limit: Decimal,
    pub linked_ledger_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProductKind {
    Goods,
    Service,
    Combo,
}

impl ProductKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Goods => "Goods",
            Self::Service => "Service",
            Self::Combo => "Combo",
        }
    }
    pub fn all() -> &'static [Self] {
        &[Self::Goods, Self::Service, Self::Combo]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductAttributeValue {
    pub id: String,
    pub attribute_id: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductAttribute {
    pub id: String,
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductTemplate {
    pub id: String,
    pub name: String,
    pub category: String,
    pub hsn_sac: String,
    pub gst_rate: Decimal,
    pub kind: ProductKind,
    pub base_uom: String,
    pub attributes: Vec<ProductAttribute>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductVariant {
    pub id: String,
    pub template_id: String,
    pub sku: String,
    pub barcode: String,
    pub attr_combo: String,
    pub cost_price: Decimal,
    pub sale_price: Decimal,
    pub kind: ProductKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UomCategory {
    pub id: String,
    pub name: String,
    pub base_uom: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UomConversion {
    pub id: String,
    pub category_id: String,
    pub from_uom: String,
    pub to_uom: String,
    pub factor: Decimal,
}

pub fn convert_uom(qty: Decimal, factor: Decimal) -> Decimal {
    (qty * factor).round_dp(6)
}

/// Convert `qty` between `from_uom` and `to_uom` within the same UoM category.
/// Rejects cross-category conversions with `ErpError::IncompatibleUom`.
pub fn convert_qty(
    qty: Decimal,
    from_uom: &str,
    to_uom: &str,
    categories: &[UomCategory],
    conversions: &[UomConversion],
) -> Result<Decimal, ErpError> {
    if from_uom.eq_ignore_ascii_case(to_uom) {
        return Ok(qty.round_dp(6));
    }
    // Direct conversion match
    if let Some(conv) = conversions.iter().find(|c| {
        c.from_uom.eq_ignore_ascii_case(from_uom) && c.to_uom.eq_ignore_ascii_case(to_uom)
    }) {
        return Ok((qty * conv.factor).round_dp(6));
    }
    if let Some(rev) = conversions.iter().find(|c| {
        c.from_uom.eq_ignore_ascii_case(to_uom) && c.to_uom.eq_ignore_ascii_case(from_uom)
    }) {
        if rev.factor.is_zero() {
            return Err(ErpError::ValidationError("Zero UoM factor".into()));
        }
        return Ok((qty / rev.factor).round_dp(6));
    }
    // Resolve both to their category base unit
    let find_in_cat = |uom: &str| -> Option<(String, Decimal)> {
        if let Some(cat) = categories.iter().find(|c| c.base_uom.eq_ignore_ascii_case(uom)) {
            return Some((cat.id.clone(), Decimal::ONE));
        }
        for conv in conversions {
            if conv.from_uom.eq_ignore_ascii_case(uom) {
                if let Some(cat) = categories.iter().find(|c| c.id == conv.category_id) {
                    if conv.to_uom.eq_ignore_ascii_case(&cat.base_uom) {
                        return Some((cat.id.clone(), conv.factor));
                    }
                }
            }
        }
        None
    };
    match (find_in_cat(from_uom), find_in_cat(to_uom)) {
        (Some((c1, f1)), Some((c2, f2))) if c1 == c2 && !f2.is_zero() => {
            Ok((qty * f1 / f2).round_dp(6))
        }
        _ => Err(ErpError::IncompatibleUom {
            from: from_uom.to_string(),
            to: to_uom.to_string(),
        }),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductPackaging {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub qty_per_pack: Decimal,
    pub barcode: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequence_uom_and_attachment_sha256() {
        let mut seq = DocumentSequence {
            id: "seq_inv".into(),
            code: "INV".into(),
            name: "Sales Invoice".into(),
            prefix: "INV/26-27/".into(),
            suffix: String::new(),
            padding: 4,
            next_number: 1,
            reset_policy: SequenceResetPolicy::FiscalYear,
            gapless: true,
        };
        assert_eq!(seq.format_next(), "INV/26-27/0001");
        assert_eq!(seq.format_next(), "INV/26-27/0002");

        let kg = convert_uom(Decimal::from(2), Decimal::from(1000));
        assert_eq!(kg, Decimal::from(2000));

        let hash = Attachment::compute_sha256(b"tcraft-core");
        assert_eq!(hash.len(), 64);
    }

    #[test]
    fn test_totp_window_validation_and_fy_reset() {
        let secret = b"TCRAFT_BASE32_SECRET_KEY";
        let t0 = 1_770_000_000u64;
        let code_now = generate_totp_code(secret, t0);
        let code_prev = generate_totp_code(secret, t0 - 30);
        let code_far = generate_totp_code(secret, t0 - 180);
        assert!(verify_totp_code(secret, &code_now, t0, 1));
        assert!(verify_totp_code(secret, &code_prev, t0, 1));
        assert!(!verify_totp_code(secret, &code_far, t0, 1));
        assert!(!verify_totp_code(secret, "bad", t0, 1));

        let mut seq = DocumentSequence {
            id: "s1".into(),
            code: "INV".into(),
            name: "Invoice".into(),
            prefix: "INV/".into(),
            suffix: String::new(),
            padding: 4,
            next_number: 5,
            reset_policy: SequenceResetPolicy::FiscalYear,
            gapless: true,
        };
        let mut last_key = "FY2025-26".to_string();
        let next = seq.next_number_for_date("2026-04-01", &mut last_key);
        assert_eq!(last_key, "FY2026-27");
        assert_eq!(next, "INV/0001");
    }

    #[test]
    fn test_cross_category_uom_rejection_and_chatter_diff() {
        let cats = vec![
            UomCategory { id: "weight".into(), name: "Weight".into(), base_uom: "g".into() },
            UomCategory { id: "length".into(), name: "Length".into(), base_uom: "m".into() },
        ];
        let convs = vec![
            UomConversion {
                id: "c1".into(),
                category_id: "weight".into(),
                from_uom: "kg".into(),
                to_uom: "g".into(),
                factor: Decimal::from(1000),
            },
            UomConversion {
                id: "c2".into(),
                category_id: "length".into(),
                from_uom: "cm".into(),
                to_uom: "m".into(),
                factor: Decimal::new(1, 2),
            },
        ];
        assert_eq!(
            convert_qty(Decimal::from(3), "kg", "g", &cats, &convs).unwrap(),
            Decimal::from(3000)
        );
        let err = convert_qty(Decimal::from(1), "kg", "m", &cats, &convs).unwrap_err();
        assert!(matches!(err, ErpError::IncompatibleUom { .. }));

        let old = serde_json::json!({"name": "A", "credit_limit": "1000"});
        let new = serde_json::json!({"name": "A", "credit_limit": "5000"});
        let diff = record_diff("Partner", "p1", &old, &new, "admin", "2026-12-01T10:00:00Z").unwrap();
        assert_eq!(diff.kind, ChatterKind::SystemDiff);
        assert!(diff.body.contains("credit_limit"));
    }
}
