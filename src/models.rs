use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutBinding {
    pub action_id: String,
    pub label: String,
    pub modifier: String, // "None", "Ctrl", "Alt"
    pub key: String,      // "F1".."F12", "A".."Z"
}

impl ShortcutBinding {
    pub fn display(&self) -> String {
        if self.modifier == "None" {
            self.key.clone()
        } else {
            format!("{}+{}", self.modifier, self.key)
        }
    }
}

pub fn default_shortcuts() -> Vec<ShortcutBinding> {
    vec![
        ShortcutBinding { action_id: "goto".into(), label: "Go To (New Tab)".into(), modifier: "Alt".into(), key: "G".into() },
        ShortcutBinding { action_id: "switch_to".into(), label: "Switch To (Open Tabs / Jump)".into(), modifier: "Ctrl".into(), key: "G".into() },
        ShortcutBinding { action_id: "more_details".into(), label: "More Details (Voucher)".into(), modifier: "Ctrl".into(), key: "I".into() },
        ShortcutBinding { action_id: "settings".into(), label: "Company Settings".into(), modifier: "Alt".into(), key: "K".into() },
        ShortcutBinding { action_id: "calc".into(), label: "Calculator".into(), modifier: "Ctrl".into(), key: "N".into() },
        ShortcutBinding { action_id: "switch_company".into(), label: "Switch Company".into(), modifier: "None".into(), key: "F3".into() },
        ShortcutBinding { action_id: "contra".into(), label: "Contra Voucher".into(), modifier: "None".into(), key: "F4".into() },
        ShortcutBinding { action_id: "payment".into(), label: "Payment Voucher".into(), modifier: "None".into(), key: "F5".into() },
        ShortcutBinding { action_id: "receipt".into(), label: "Receipt Voucher".into(), modifier: "None".into(), key: "F6".into() },
        ShortcutBinding { action_id: "journal".into(), label: "Journal Voucher".into(), modifier: "None".into(), key: "F7".into() },
        ShortcutBinding { action_id: "sales".into(), label: "Sales Voucher".into(), modifier: "None".into(), key: "F8".into() },
        ShortcutBinding { action_id: "purchase".into(), label: "Purchase Voucher".into(), modifier: "None".into(), key: "F9".into() },
        ShortcutBinding { action_id: "other_vouchers".into(), label: "Other Vouchers List".into(), modifier: "None".into(), key: "F10".into() },
        ShortcutBinding { action_id: "features".into(), label: "Company Features".into(), modifier: "None".into(), key: "F11".into() },
        ShortcutBinding { action_id: "security".into(), label: "Security & Audit".into(), modifier: "None".into(), key: "F12".into() },
        ShortcutBinding { action_id: "save_voucher".into(), label: "Accept & Save Voucher".into(), modifier: "Ctrl".into(), key: "A".into() },
        ShortcutBinding { action_id: "debit_note".into(), label: "Debit Note Voucher".into(), modifier: "Alt".into(), key: "F5".into() },
        ShortcutBinding { action_id: "credit_note".into(), label: "Credit Note Voucher".into(), modifier: "Alt".into(), key: "F6".into() },
        ShortcutBinding { action_id: "day_book".into(), label: "Day Book".into(), modifier: "Alt".into(), key: "D".into() },
        ShortcutBinding { action_id: "masters".into(), label: "Masters & XML Exchange".into(), modifier: "Alt".into(), key: "M".into() },
        ShortcutBinding { action_id: "bill_outstanding".into(), label: "Bill-wise Outstanding & Aging".into(), modifier: "Alt".into(), key: "O".into() },
        ShortcutBinding { action_id: "ledger_statement".into(), label: "Ledger Account Statement".into(), modifier: "Alt".into(), key: "S".into() },
        ShortcutBinding { action_id: "analytics_charts".into(), label: "Visual Analytics & Charts".into(), modifier: "Alt".into(), key: "V".into() },
        ShortcutBinding { action_id: "balance_sheet".into(), label: "Balance Sheet".into(), modifier: "Alt".into(), key: "B".into() },
        ShortcutBinding { action_id: "profit_loss".into(), label: "Profit & Loss A/c".into(), modifier: "Alt".into(), key: "P".into() },
        ShortcutBinding { action_id: "trial_balance".into(), label: "Trial Balance".into(), modifier: "Alt".into(), key: "T".into() },
        ShortcutBinding { action_id: "ratio_analysis".into(), label: "Ratio Analysis".into(), modifier: "Alt".into(), key: "R".into() },
        ShortcutBinding { action_id: "edit_log".into(), label: "Edit Log (Audit Trail)".into(), modifier: "Alt".into(), key: "E".into() },
        ShortcutBinding { action_id: "help".into(), label: "Help & Ind AS Guide".into(), modifier: "None".into(), key: "F1".into() },
        ShortcutBinding { action_id: "cancel_voucher".into(), label: "Cancel Voucher".into(), modifier: "Alt".into(), key: "X".into() },
        ShortcutBinding { action_id: "shut_company".into(), label: "Shut / Lock Company".into(), modifier: "Ctrl".into(), key: "F3".into() },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteAccessGrant {
    pub id: String,
    pub label: String,
    pub role: UserRole,
    pub token: String,
    pub read_only: bool,
    pub active: bool,
    pub created_by: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WhatsAppConfig {
    pub default_country_code: String,
    pub cloud_api_phone_id: String,
    pub cloud_api_token: String,
}

impl Default for WhatsAppConfig {
    fn default() -> Self {
        Self {
            default_country_code: "+91".into(),
            cloud_api_phone_id: String::new(),
            cloud_api_token: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VoucherMoreDetails {
    pub internal_notes: String,
    pub party_relationship: String,
    pub contact_person: String,
    pub secondary_address: String,
    pub order_no: String,
    pub despatch_doc_no: String,
    pub carrier_name: String,
    pub destination: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedReportView {
    pub id: String,
    pub name: String,
    pub screen_key: String,
    pub include_post_dated: bool,
    pub detailed_report: bool,
    pub bs_vertical_format: bool,
    pub gst_period: String,
    pub daybook_filter: String,
    pub ledger_id: String,
    pub created_at: String,
}

impl Default for SavedReportView {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            screen_key: "BalanceSheet".into(),
            include_post_dated: false,
            detailed_report: true,
            bs_vertical_format: false,
            gst_period: String::new(),
            daybook_filter: String::new(),
            ledger_id: String::new(),
            created_at: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceData {
    pub companies: Vec<Company>,
    pub active_company_id: String,
    pub group_companies: Vec<GroupCompany>,
    #[serde(default = "default_shortcuts")]
    pub shortcuts: Vec<ShortcutBinding>,
    #[serde(default)]
    pub default_export_dir: String,
    #[serde(default)]
    pub theme: crate::theme_engine::ThemeConfig,
    #[serde(default)]
    pub setup_mode: crate::auth::SetupMode,
    #[serde(default)]
    pub auth_users: Vec<crate::auth::AuthUser>,
    #[serde(default = "crate::cloud_sync::default_cloud_connectors")]
    pub cloud_connectors: Vec<crate::cloud_sync::CloudConnectorConfig>,
    #[serde(default)]
    pub remote_dbs: Vec<crate::cloud_sync::RemoteDbConfig>,
    #[serde(default)]
    pub pos_shifts: Vec<crate::pos::PosShiftSession>,
    #[serde(default)]
    pub pos_held_bills: Vec<crate::pos::PosHeldBill>,
    #[serde(default)]
    pub remote_grants: Vec<RemoteAccessGrant>,
    #[serde(default)]
    pub whatsapp: WhatsAppConfig,
    #[serde(default)]
    pub lan_bind_all_interfaces: bool,
    #[serde(default)]
    pub lan_peer_url: String,
    #[serde(default)]
    pub workspace_revision: u64,
    #[serde(default)]
    pub saved_views: Vec<SavedReportView>,
    #[serde(default)]
    pub voucher_more_details: std::collections::HashMap<String, VoucherMoreDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupCompany {
    pub id: String,
    pub name: String,
    pub member_company_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub mailing_name: String,
    pub addresses: Vec<String>,
    pub country: String,
    pub state: String,
    pub state_code: String,
    pub pin_code: String,
    pub phone: String,
    pub mobile: String,
    pub fax: String,
    pub email: String,
    pub website: String,
    pub currency_symbol: String,
    pub currency_formal_name: String,
    pub sub_unit: String,
    pub financial_year_start: String, // YYYY-MM-DD
    pub books_beginning_from: String, // YYYY-MM-DD
    pub features: CompanyFeatures,
    pub security: CompanySecurity,
    pub bank_accounts: Vec<BankAccount>,
    pub default_invoice_template: InvoiceTemplate,
    pub groups: Vec<AccountGroup>,
    pub ledgers: Vec<Ledger>,
    pub cost_centres: Vec<CostCentre>,
    pub currencies: Vec<CurrencyMaster>,
    pub stock_groups: Vec<String>,
    pub stock_categories: Vec<String>,
    pub units: Vec<UnitOfMeasure>,
    pub godowns: Vec<String>,
    pub stock_items: Vec<StockItem>,
    pub employees: Vec<Employee>,
    pub employee_groups: Vec<String>,
    pub payroll_units: Vec<String>,
    pub gst_registrations: Vec<GstRegistration>,
    pub vouchers: Vec<Voucher>,
    pub edit_logs: Vec<EditLogEntry>,
    #[serde(default)]
    pub portals: PortalSettings,
    #[serde(default)]
    pub budgets: Vec<BudgetEntry>,
    #[serde(default)]
    pub tds_tcs_entries: Vec<TdsTcsEntry>,
    #[serde(default)]
    pub stock_batches: Vec<StockBatch>,
    #[serde(default)]
    pub reorder_levels: std::collections::HashMap<String, f64>,
    #[serde(default)]
    pub attendance: Vec<AttendanceRecord>,
    #[serde(default)]
    pub users: Vec<AppUser>,
    #[serde(default)]
    pub branches: Vec<BranchOffice>,
    #[serde(default)]
    pub vehicles: Vec<VehicleMaster>,
    #[serde(default)]
    pub lorry_receipts: Vec<LorryReceipt>,
    #[serde(default)]
    pub trips: Vec<TripDispatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetEntry {
    pub id: String,
    pub name: String,
    pub target_ledger_or_group: String,
    pub period: String,
    pub budgeted_amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TdsTcsEntry {
    pub id: String,
    pub date: String,
    pub party_name: String,
    pub pan: String,
    pub section: String,
    pub nature: String,
    pub gross_amount: f64,
    pub rate_pct: f64,
    pub tax_amount: f64,
    pub is_tcs: bool,
    pub settled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockBatch {
    pub id: String,
    pub stock_item_id: String,
    pub batch_no: String,
    pub godown: String,
    pub qty: f64,
    pub mfg_date: String,
    pub expiry_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecord {
    pub id: String,
    pub employee_id: String,
    pub month: String, // YYYY-MM
    pub days_present: f64,
    pub overtime_hours: f64,
    pub advance_recovery: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserRole {
    Admin,
    Accountant,
    Auditor,
    LogisticsOperator,
    Viewer,
}

impl UserRole {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Admin => "Administrator",
            Self::Accountant => "Accountant",
            Self::Auditor => "Auditor (Read-Only)",
            Self::LogisticsOperator => "Logistics Operator",
            Self::Viewer => "Viewer",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[
            Self::Admin,
            Self::Accountant,
            Self::Auditor,
            Self::LogisticsOperator,
            Self::Viewer,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppUser {
    pub id: String,
    pub username: String,
    pub role: UserRole,
    pub can_create_vouchers: bool,
    pub can_alter_vouchers: bool,
    pub can_view_reports: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchOffice {
    pub id: String,
    pub code: String,
    pub name: String,
    pub city: String,
    pub state_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleMaster {
    pub id: String,
    pub reg_no: String,
    pub owner_name: String,
    pub driver_name: String,
    pub driver_phone: String,
    pub capacity_tons: f64,
    pub is_owned: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LrStatus {
    #[default]
    Booked,
    InTransit,
    Delivered,
    Returned,
    Cancelled,
}

impl LrStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Booked => "Booked",
            Self::InTransit => "In Transit",
            Self::Delivered => "Delivered (POD)",
            Self::Returned => "Returned",
            Self::Cancelled => "Cancelled",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[
            Self::Booked,
            Self::InTransit,
            Self::Delivered,
            Self::Returned,
            Self::Cancelled,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LorryReceipt {
    pub id: String,
    pub lr_number: String,
    pub date: String,
    pub branch_code: String,
    pub consignor: String,
    pub consignee: String,
    pub billing_party_id: String,
    pub from_station: String,
    pub to_station: String,
    pub packages: u32,
    pub goods_desc: String,
    pub actual_weight: f64,
    pub charged_weight: f64,
    pub freight_amount: f64,
    pub hamali_loading: f64,
    pub other_charges: f64,
    pub total_freight: f64,
    pub vehicle_id: String,
    pub eway_bill_no: String,
    pub status: LrStatus,
    pub pod_ref: String,
    pub shortage_damage_note: String,
    pub billed_voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TripDispatch {
    pub id: String,
    pub trip_no: String,
    pub date: String,
    pub vehicle_id: String,
    pub branch_code: String,
    pub route: String,
    pub lr_ids: Vec<String>,
    pub hire_payable: f64,
    pub diesel_expense: f64,
    pub toll_parking: f64,
    pub loading_unloading: f64,
    pub advance_paid: f64,
    pub settled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PortalSettings {
    // GST Websites & APIs
    pub gst_portal_url: String,
    pub einvoice_portal_url: String,
    pub ewaybill_portal_url: String,
    pub gst_ims_api_url: String,
    pub gst_portal_username: String,
    pub gst_gsp_client_id: String,
    pub gst_gsp_client_secret: String,
    pub gst_auto_sync_ims: bool,
    // Banking Websites & PrimeBanking Webhooks
    pub bank_portal_url: String,
    pub bank_api_endpoint: String,
    pub webhook_port: u16,
    pub webhook_secret: String,
    pub webhook_callback_url: String,
    pub bank_auto_reconcile_webhooks: bool,
}

impl Default for PortalSettings {
    fn default() -> Self {
        Self {
            gst_portal_url: "https://www.gst.gov.in".into(),
            einvoice_portal_url: "https://einvoice1.gst.gov.in".into(),
            ewaybill_portal_url: "https://ewaybillgst.gov.in".into(),
            gst_ims_api_url: "https://api.gst.gov.in/ims/v1/invoices".into(),
            gst_portal_username: String::new(),
            gst_gsp_client_id: String::new(),
            gst_gsp_client_secret: String::new(),
            gst_auto_sync_ims: false,
            bank_portal_url: "https://netbanking.hdfcbank.com".into(),
            bank_api_endpoint: String::new(),
            webhook_port: 8787,
            webhook_secret: "tcraft-webhook-secret".into(),
            webhook_callback_url: "http://127.0.0.1:8787/api/v1/webhooks/bank".into(),
            bank_auto_reconcile_webhooks: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyFeatures {
    // Accounting
    pub maintain_accounts: bool,
    pub bill_wise_entry: bool,
    pub cost_centres: bool,
    pub interest_calculation: bool,
    // Inventory
    pub maintain_inventory: bool,
    pub integrate_accounts_inventory: bool,
    pub multiple_godowns: bool,
    pub batches_expiry: bool,
    // Taxation (India GST)
    pub enable_gst: bool,
    pub gstin: String,
    pub gst_registration_type: GstRegistrationType,
    pub enable_e_invoice: bool,
    pub enable_e_way_bill: bool,
    pub enable_tds: bool,
    // Payroll
    pub enable_payroll: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GstRegistrationType {
    Regular,
    Composition,
    Unregistered,
    Sez,
}

#[allow(dead_code)]
impl GstRegistrationType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::Composition => "Composition",
            Self::Unregistered => "Unregistered / Consumer",
            Self::Sez => "SEZ Unit / Developer",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[Self::Regular, Self::Composition, Self::Unregistered, Self::Sez]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanySecurity {
    pub edit_log_enabled: bool,
    pub vault_enabled: bool,
    pub vault_password_hint: String,
    pub user_access_control: bool,
    pub admin_username: String,
    #[serde(alias = "tally_audit")]
    pub tcraft_audit: bool,
    #[serde(default)]
    pub vault_password_hash: String,
    #[serde(default)]
    pub admin_password_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChequeBookRange {
    pub id: String,
    pub from_no: u64,
    pub to_no: u64,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BankTransactionType {
    #[default]
    Cheque,
    Atm,
    Card,
    EFundTransfer,
    Cash,
}

impl BankTransactionType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Cheque => "Cheque",
            Self::Atm => "ATM",
            Self::Card => "Card",
            Self::EFundTransfer => "e-Fund Transfer (NEFT/RTGS/IMPS)",
            Self::Cash => "Cash",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[Self::Cheque, Self::Atm, Self::Card, Self::EFundTransfer, Self::Cash]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankAccount {
    pub id: String,
    pub bank_name: String,
    pub account_holder: String,
    pub account_number: String,
    pub ifsc_code: String,
    pub branch: String,
    pub account_type: BankAccountType,
    pub upi_id: String,
    pub upi_merchant_name: String,
    pub is_default: bool,
    pub cheque_printing_enabled: bool,
    pub opening_balance: f64,
    #[serde(default)]
    pub portal_url: String,
    #[serde(default)]
    pub cheque_books: Vec<ChequeBookRange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BankAccountType {
    Current,
    Savings,
    Overdraft,
}

impl BankAccountType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Current => "Current",
            Self::Savings => "Savings",
            Self::Overdraft => "Overdraft / CC",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[Self::Current, Self::Savings, Self::Overdraft]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvoiceTemplate {
    ClassicTaxInvoice,
    ModernMinimal,
    CompactPos,
    DetailedGstEInvoice,
    TallyGoodsInvoice,
    TallyServicesInvoice,
}

impl InvoiceTemplate {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ClassicTaxInvoice => "Classic Tax Invoice (TCraft Standard)",
            Self::ModernMinimal => "Modern Minimal (Clean Indigo)",
            Self::CompactPos => "Compact / POS Receipt",
            Self::DetailedGstEInvoice => "Detailed GST & e-Invoice (IRN + HSN)",
            Self::TallyGoodsInvoice => "Tcraft Goods Tax Invoice (Blue & Cream)",
            Self::TallyServicesInvoice => "Tcraft Services Tax Invoice (Blue & Cream)",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[
            Self::ClassicTaxInvoice,
            Self::ModernMinimal,
            Self::CompactPos,
            Self::DetailedGstEInvoice,
            Self::TallyGoodsInvoice,
            Self::TallyServicesInvoice,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupNature {
    Assets,
    Liabilities,
    Income,
    Expenses,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountGroup {
    pub name: String,
    pub parent: String,
    pub nature: GroupNature,
    pub is_gross_profit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrCr {
    Dr,
    Cr,
}

impl DrCr {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Dr => "Dr",
            Self::Cr => "Cr",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ledger {
    pub id: String,
    pub name: String,
    pub group: String,
    pub opening_balance: f64,
    pub opening_drcr: DrCr,
    pub gstin: String,
    pub state: String,
    pub state_code: String,
    pub pan: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub credit_limit: f64,
    pub gst_rate: f64,
    pub is_bank_ledger: bool,
    #[serde(default)]
    pub maintain_bill_by_bill: bool,
    #[serde(default)]
    pub default_credit_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostCentre {
    pub id: String,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrencyMaster {
    pub symbol: String,
    pub formal_name: String,
    pub rate_per_base: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitOfMeasure {
    pub symbol: String,
    pub formal_name: String,
    pub uqc: String, // GST Unique Quantity Code e.g. NOS, KGS, PCS
    pub decimal_places: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Taxability {
    Taxable,
    Exempt,
    NilRated,
    NonGst,
}

#[allow(dead_code)]
impl Taxability {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Taxable => "Taxable",
            Self::Exempt => "Exempt",
            Self::NilRated => "Nil Rated",
            Self::NonGst => "Non-GST",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[Self::Taxable, Self::Exempt, Self::NilRated, Self::NonGst]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockItem {
    pub id: String,
    pub name: String,
    pub group: String,
    pub category: String,
    pub unit: String,
    pub godown: String,
    pub hsn_sac: String,
    pub taxability: Taxability,
    pub gst_rate: f64,
    pub cess_rate: f64,
    pub opening_qty: f64,
    pub opening_rate: f64,
    pub standard_selling_price: f64,
    pub is_service: bool,
    #[serde(default)]
    pub barcode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employee {
    pub id: String,
    pub name: String,
    pub group: String,
    pub designation: String,
    pub pan: String,
    pub uan: String,
    #[serde(default)]
    pub esi_number: String,
    pub bank_account: String,
    #[serde(default)]
    pub ifsc_code: String,
    pub monthly_basic: f64,
    #[serde(default)]
    pub hra: f64,
    #[serde(default)]
    pub conveyance: f64,
    #[serde(default)]
    pub pf_applicable: bool,
    #[serde(default)]
    pub esi_applicable: bool,
    #[serde(default)]
    pub pt_applicable: bool,
    #[serde(default)]
    pub tds_monthly: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GstRegistration {
    pub id: String,
    pub state: String,
    pub state_code: String,
    pub gstin: String,
    pub registration_type: GstRegistrationType,
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoucherType {
    Contra,        // F4
    Payment,       // F5
    DebitNote,     // Alt+F5
    RejectionOut,  // Ctrl+F5
    Receipt,       // F6
    CreditNote,    // Alt+F6
    RejectionIn,   // Ctrl+F6
    Journal,       // F7
    StockJournal,  // Alt+F7
    PhysicalStock, // Ctrl+F7
    Sales,         // F8
    DeliveryNote,  // Alt+F8
    SalesOrder,    // Ctrl+F8
    Purchase,      // F9
    ReceiptNote,   // Alt+F9
    PurchaseOrder, // Ctrl+F9
    Payroll,       // Ctrl+F4
}

impl VoucherType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Contra => "Contra",
            Self::Payment => "Payment",
            Self::DebitNote => "Debit Note",
            Self::RejectionOut => "Rejection Out",
            Self::Receipt => "Receipt",
            Self::CreditNote => "Credit Note",
            Self::RejectionIn => "Rejection In",
            Self::Journal => "Journal",
            Self::StockJournal => "Stock Journal",
            Self::PhysicalStock => "Physical Stock",
            Self::Sales => "Sales",
            Self::DeliveryNote => "Delivery Note",
            Self::SalesOrder => "Sales Order",
            Self::Purchase => "Purchase",
            Self::ReceiptNote => "Receipt Note",
            Self::PurchaseOrder => "Purchase Order",
            Self::Payroll => "Payroll",
        }
    }

    pub fn shortcut(&self) -> &'static str {
        match self {
            Self::Contra => "F4",
            Self::Payment => "F5",
            Self::DebitNote => "Alt+F5",
            Self::RejectionOut => "Ctrl+F5",
            Self::Receipt => "F6",
            Self::CreditNote => "Alt+F6",
            Self::RejectionIn => "Ctrl+F6",
            Self::Journal => "F7",
            Self::StockJournal => "Alt+F7",
            Self::PhysicalStock => "Ctrl+F7",
            Self::Sales => "F8",
            Self::DeliveryNote => "Alt+F8",
            Self::SalesOrder => "Ctrl+F8",
            Self::Purchase => "F9",
            Self::ReceiptNote => "Alt+F9",
            Self::PurchaseOrder => "Ctrl+F9",
            Self::Payroll => "Ctrl+F4",
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            Self::Contra
            | Self::Payment
            | Self::DebitNote
            | Self::Receipt
            | Self::CreditNote
            | Self::Journal
            | Self::Sales
            | Self::Purchase => "Accounting",
            Self::RejectionOut
            | Self::RejectionIn
            | Self::StockJournal
            | Self::PhysicalStock
            | Self::DeliveryNote
            | Self::ReceiptNote => "Inventory",
            Self::SalesOrder | Self::PurchaseOrder => "Order",
            Self::Payroll => "Payroll",
        }
    }

    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[
            Self::Contra,
            Self::Payment,
            Self::DebitNote,
            Self::RejectionOut,
            Self::Receipt,
            Self::CreditNote,
            Self::RejectionIn,
            Self::Journal,
            Self::StockJournal,
            Self::PhysicalStock,
            Self::Sales,
            Self::DeliveryNote,
            Self::SalesOrder,
            Self::Purchase,
            Self::ReceiptNote,
            Self::PurchaseOrder,
            Self::Payroll,
        ]
    }

    pub fn affects_accounts(&self) -> bool {
        matches!(
            self,
            Self::Contra
                | Self::Payment
                | Self::DebitNote
                | Self::Receipt
                | Self::CreditNote
                | Self::Journal
                | Self::Sales
                | Self::Purchase
                | Self::Payroll
        )
    }

    pub fn supports_items(&self) -> bool {
        matches!(
            self,
            Self::Sales
                | Self::Purchase
                | Self::DebitNote
                | Self::CreditNote
                | Self::DeliveryNote
                | Self::ReceiptNote
                | Self::SalesOrder
                | Self::PurchaseOrder
                | Self::StockJournal
                | Self::PhysicalStock
                | Self::RejectionOut
                | Self::RejectionIn
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoucherMode {
    ItemInvoice,
    AccountingInvoice,
    AsVoucher,
}

impl VoucherMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ItemInvoice => "Item Invoice",
            Self::AccountingInvoice => "Accounting Invoice",
            Self::AsVoucher => "As Voucher",
        }
    }
    pub fn next(&self) -> Self {
        match self {
            Self::ItemInvoice => Self::AccountingInvoice,
            Self::AccountingInvoice => Self::AsVoucher,
            Self::AsVoucher => Self::ItemInvoice,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillReferenceType {
    NewRef,
    AgstRef,
    Advance,
    OnAccount,
}

impl BillReferenceType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::NewRef => "New Ref",
            Self::AgstRef => "Agst Ref",
            Self::Advance => "Advance",
            Self::OnAccount => "On Account",
        }
    }

    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[Self::NewRef, Self::AgstRef, Self::Advance, Self::OnAccount]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillAllocation {
    pub ledger_id: String,
    pub bill_name: String,
    pub reference_type: BillReferenceType,
    pub credit_period_days: u32,
    pub due_date: String, // YYYY-MM-DD
    pub amount: f64,
    pub drcr: DrCr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherLedgerEntry {
    pub ledger_id: String,
    pub drcr: DrCr,
    pub amount: f64,
    pub cost_centre: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherItemLine {
    pub stock_item_id: String,
    pub description: String,
    pub hsn_sac: String,
    pub godown: String,
    pub qty: f64,
    pub unit: String,
    pub rate: f64,
    pub discount_pct: f64,
    pub taxable_value: f64,
    pub gst_rate: f64,
    pub cgst: f64,
    pub sgst: f64,
    pub igst: f64,
    pub cess: f64,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voucher {
    pub id: String,
    pub voucher_type: VoucherType,
    pub voucher_number: String,
    pub date: String, // YYYY-MM-DD
    pub mode: VoucherMode,
    pub party_ledger_id: String,
    pub sales_or_purchase_ledger_id: String,
    pub place_of_supply: String,
    pub place_of_supply_code: String,
    pub reverse_charge: bool,
    pub is_post_dated: bool,
    pub is_optional: bool,
    pub is_cancelled: bool,
    pub entries: Vec<VoucherLedgerEntry>,
    pub items: Vec<VoucherItemLine>,
    pub total_taxable: f64,
    pub total_cgst: f64,
    pub total_sgst: f64,
    pub total_igst: f64,
    pub total_cess: f64,
    pub grand_total: f64,
    pub narration: String,
    pub irn: String,
    pub ack_no: String,
    pub ack_date: String,
    pub eway_bill_no: String,
    pub bank_account_id: String,
    pub cheque_no: String,
    pub reconciled_date: Option<String>,
    pub bank_ref: String,
    #[serde(default)]
    pub bill_allocations: Vec<BillAllocation>,
    #[serde(default)]
    pub bank_tx_type: BankTransactionType,
    #[serde(default)]
    pub round_off: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditLogEntry {
    pub timestamp: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub summary: String,
    pub user: String,
}
