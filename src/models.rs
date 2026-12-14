pub use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
pub use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

#[inline]
pub fn dec(v: f64) -> Decimal {
    Decimal::from_f64(v).unwrap_or(Decimal::ZERO)
}

#[inline]
pub fn dec_to_f64(v: Decimal) -> f64 {
    v.to_f64().unwrap_or(0.0)
}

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
        ShortcutBinding { action_id: "toggle_chatter".into(), label: "ERP: Toggle Chatter Drawer".into(), modifier: "Ctrl+Shift".into(), key: "C".into() },
        ShortcutBinding { action_id: "erp_partners".into(), label: "ERP: Unified Partner Directory".into(), modifier: "Ctrl+Shift".into(), key: "P".into() },
        ShortcutBinding { action_id: "erp_pickings".into(), label: "ERP: Transfer Pickings".into(), modifier: "Ctrl+Shift".into(), key: "I".into() },
        ShortcutBinding { action_id: "erp_purchase_rfqs".into(), label: "ERP: Purchase RFQs".into(), modifier: "Ctrl+Shift".into(), key: "R".into() },
        ShortcutBinding { action_id: "erp_crm".into(), label: "ERP: CRM Pipeline".into(), modifier: "Ctrl+Shift".into(), key: "L".into() },
        ShortcutBinding { action_id: "erp_sales_quotes".into(), label: "ERP: Sales Quotations".into(), modifier: "Ctrl+Shift".into(), key: "Q".into() },
        ShortcutBinding { action_id: "erp_mo".into(), label: "ERP: Manufacturing Orders".into(), modifier: "Ctrl+Shift".into(), key: "M".into() },
        ShortcutBinding { action_id: "erp_time_off".into(), label: "ERP: HR / Time Off Calendar".into(), modifier: "Ctrl+Shift".into(), key: "H".into() },
        ShortcutBinding { action_id: "erp_projects".into(), label: "ERP: Project Kanban".into(), modifier: "Ctrl+Shift".into(), key: "K".into() },
        ShortcutBinding { action_id: "erp_marketing".into(), label: "ERP: Email & SMS Marketing".into(), modifier: "Ctrl+Shift".into(), key: "E".into() },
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
    #[serde(default)]
    pub notifications: Vec<tcraft_acct_parity::AppNotification>,
    #[serde(default)]
    pub backup_schedules: Vec<tcraft_acct_parity::BackupScheduleSpec>,
    #[serde(default)]
    pub backup_history: Vec<tcraft_acct_parity::BackupRecordEntry>,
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
    pub reorder_levels: std::collections::HashMap<String, Decimal>,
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
    #[serde(default)]
    pub model_permissions: Vec<tcraft_core::ModelPermission>,
    #[serde(default)]
    pub record_rules: Vec<tcraft_core::RecordRule>,
    #[serde(default)]
    pub sequences: Vec<tcraft_core::DocumentSequence>,
    #[serde(default)]
    pub cron_jobs: Vec<tcraft_core::CronJob>,
    #[serde(default)]
    pub attachments: Vec<tcraft_core::Attachment>,
    #[serde(default)]
    pub chatter_messages: Vec<tcraft_core::ChatterMessage>,
    #[serde(default)]
    pub scheduled_activities: Vec<tcraft_core::ScheduledActivity>,
    #[serde(default)]
    pub email_templates: Vec<tcraft_core::EmailTemplate>,
    #[serde(default)]
    pub partners: Vec<tcraft_core::Partner>,
    #[serde(default)]
    pub product_templates: Vec<tcraft_core::ProductTemplate>,
    #[serde(default)]
    pub product_variants: Vec<tcraft_core::ProductVariant>,
    #[serde(default)]
    pub uom_categories: Vec<tcraft_core::UomCategory>,
    #[serde(default)]
    pub uom_conversions: Vec<tcraft_core::UomConversion>,
    #[serde(default)]
    pub product_packagings: Vec<tcraft_core::ProductPackaging>,
    // Phase 1: Finance, Accounting & India GST Gaps
    #[serde(default)]
    pub lock_date_all: Option<String>,
    #[serde(default)]
    pub lock_date_tax: Option<String>,
    #[serde(default)]
    pub lock_date_adviser: Option<String>,
    #[serde(default)]
    pub fiscal_positions: Vec<tcraft_accounting::FiscalPosition>,
    #[serde(default)]
    pub cash_basis_tax_entries: Vec<tcraft_accounting::CashBasisTaxEntry>,
    #[serde(default)]
    pub payment_terms: Vec<tcraft_accounting::PaymentTerm>,
    #[serde(default)]
    pub followup_levels: Vec<tcraft_accounting::FollowupLevel>,
    #[serde(default)]
    pub payment_batches: Vec<tcraft_accounting::PaymentBatch>,
    #[serde(default)]
    pub analytic_plans: Vec<tcraft_accounting::AnalyticPlan>,
    #[serde(default)]
    pub analytic_accounts: Vec<tcraft_accounting::AnalyticAccount>,
    #[serde(default)]
    pub analytic_distribution_models: Vec<tcraft_accounting::AnalyticDistributionModel>,
    #[serde(default)]
    pub reconciliation_models: Vec<tcraft_accounting::ReconciliationModel>,
    #[serde(default)]
    pub fixed_assets: Vec<tcraft_accounting::FixedAsset>,
    #[serde(default)]
    pub deferred_schedules: Vec<tcraft_accounting::DeferredSchedule>,
    #[serde(default)]
    pub loan_records: Vec<tcraft_accounting::LoanRecord>,
    #[serde(default)]
    pub gsp_config: tcraft_accounting::GspConfig,
    #[serde(default)]
    pub gstr2b_records: Vec<tcraft_accounting::Gstr2bRecord>,
    #[serde(default)]
    pub bills_of_entry: Vec<tcraft_accounting::BillOfEntry>,
    // Phase 2 — Inventory & Warehouse Gaps (`tcraft-inventory`)
    #[serde(default)]
    pub stock_locations: Vec<tcraft_inventory::StockLocation>,
    #[serde(default)]
    pub warehouses: Vec<tcraft_inventory::Warehouse>,
    #[serde(default)]
    pub stock_routes: Vec<tcraft_inventory::StockRoute>,
    #[serde(default)]
    pub stock_rules: Vec<tcraft_inventory::StockRule>,
    #[serde(default)]
    pub putaway_rules: Vec<tcraft_inventory::PutawayRule>,
    #[serde(default)]
    pub stock_quants: Vec<tcraft_inventory::StockQuant>,
    #[serde(default)]
    pub stock_pickings: Vec<tcraft_inventory::StockPicking>,
    #[serde(default)]
    pub stock_lots: Vec<tcraft_inventory::StockLotSerial>,
    #[serde(default)]
    pub stock_packages: Vec<tcraft_inventory::StockPackage>,
    #[serde(default)]
    pub stock_valuation_layers: Vec<tcraft_inventory::StockValuationLayer>,
    #[serde(default)]
    pub landed_costs: Vec<tcraft_inventory::LandedCost>,
    #[serde(default)]
    pub reordering_rules: Vec<tcraft_inventory::ReorderingRule>,
    #[serde(default)]
    pub scrap_orders: Vec<tcraft_inventory::ScrapOrder>,
    #[serde(default)]
    pub batch_pickings: Vec<tcraft_inventory::BatchPicking>,
    #[serde(default)]
    pub default_costing_method: tcraft_inventory::CostingMethod,
    // Phase 4 — CRM, Sales, Loyalty & POS Gaps
    #[serde(default)]
    pub crm_stages: Vec<tcraft_crm::CrmStage>,
    #[serde(default)]
    pub sales_teams: Vec<tcraft_crm::SalesTeam>,
    #[serde(default)]
    pub crm_leads: Vec<tcraft_crm::CrmLead>,
    #[serde(default)]
    pub crm_assignment_rules: Vec<tcraft_crm::LeadAssignmentRule>,
    #[serde(default)]
    pub pricelists: Vec<tcraft_sales::Pricelist>,
    #[serde(default)]
    pub quotation_templates: Vec<tcraft_sales::QuotationTemplate>,
    #[serde(default)]
    pub sales_orders: Vec<tcraft_sales::SalesOrder>,
    #[serde(default)]
    pub loyalty_programs: Vec<tcraft_sales::LoyaltyProgram>,
    #[serde(default)]
    pub subscription_plans: Vec<tcraft_sales::SubscriptionPlan>,
    #[serde(default)]
    pub rental_orders: Vec<tcraft_sales::RentalOrder>,
    #[serde(default)]
    pub pos_offline_queue: Vec<tcraft_pos::PosOfflineOrder>,
    #[serde(default)]
    pub pos_floors: Vec<tcraft_pos::FloorPlan>,
    #[serde(default)]
    pub pos_kots: Vec<tcraft_pos::KitchenOrderTicket>,
    // Phase 5 — Manufacturing, Maintenance & Repairs (`tcraft-mrp`)
    #[serde(default)]
    pub boms: Vec<tcraft_mrp::BillOfMaterial>,
    #[serde(default)]
    pub work_centers: Vec<tcraft_mrp::WorkCenter>,
    #[serde(default)]
    pub work_orders: Vec<tcraft_mrp::WorkOrder>,
    #[serde(default)]
    pub manufacturing_orders: Vec<tcraft_mrp::ManufacturingOrder>,
    #[serde(default)]
    pub unbuild_orders: Vec<tcraft_mrp::UnbuildOrder>,
    #[serde(default)]
    pub mps_cells: Vec<tcraft_mrp::MpsGridCell>,
    #[serde(default)]
    pub quality_checks: Vec<tcraft_mrp::QualityCheck>,
    #[serde(default)]
    pub eco_orders: Vec<tcraft_mrp::EngineeringChangeOrder>,
    #[serde(default)]
    pub equipment_list: Vec<tcraft_mrp::Equipment>,
    #[serde(default)]
    pub maintenance_requests: Vec<tcraft_mrp::MaintenanceRequest>,
    #[serde(default)]
    pub repair_orders: Vec<tcraft_mrp::RepairOrder>,
    // Phase 3 — Procurement & Purchasing (`tcraft-purchase`)
    #[serde(default)]
    pub vendor_pricelists: Vec<tcraft_purchase::VendorPricelist>,
    #[serde(default)]
    pub purchase_orders: Vec<tcraft_purchase::PurchaseOrder>,
    #[serde(default)]
    pub purchase_agreements: Vec<tcraft_purchase::PurchaseAgreement>,
    // Phase 6 — Human Resources & Workforce Gaps (`tcraft-hr`)
    #[serde(default)]
    pub hr_departments: Vec<tcraft_hr::HrDepartment>,
    #[serde(default)]
    pub hr_employees: Vec<tcraft_hr::HrEmployeeProfile>,
    #[serde(default)]
    pub job_openings: Vec<tcraft_hr::JobOpening>,
    #[serde(default)]
    pub applicants: Vec<tcraft_hr::Applicant>,
    #[serde(default)]
    pub leave_types: Vec<tcraft_hr::LeaveType>,
    #[serde(default)]
    pub leave_allocations: Vec<tcraft_hr::LeaveAllocation>,
    #[serde(default)]
    pub leave_requests: Vec<tcraft_hr::LeaveRequest>,
    #[serde(default)]
    pub public_holidays: Vec<tcraft_hr::PublicHoliday>,
    #[serde(default)]
    pub attendance_punches: Vec<tcraft_hr::AttendancePunch>,
    #[serde(default)]
    pub expense_claims: Vec<tcraft_hr::ExpenseClaim>,
    #[serde(default)]
    pub vehicle_contracts: Vec<tcraft_hr::VehicleContract>,
    #[serde(default)]
    pub salary_rules: Vec<tcraft_hr::SalaryRule>,
    #[serde(default)]
    pub hr_payslips: Vec<tcraft_hr::Payslip>,
    // Phase 7 — Projects, Services & Productivity (`tcraft-projects`)
    #[serde(default)]
    pub projects: Vec<tcraft_projects::Project>,
    #[serde(default)]
    pub project_tasks: Vec<tcraft_projects::ProjectTask>,
    #[serde(default)]
    pub timesheet_entries: Vec<tcraft_projects::TimesheetEntry>,
    #[serde(default)]
    pub calendar_events: Vec<tcraft_projects::CalendarEvent>,
    #[serde(default)]
    pub todo_items: Vec<tcraft_projects::TodoItem>,
    #[serde(default)]
    pub helpdesk_tickets: Vec<tcraft_projects::HelpdeskTicket>,
    #[serde(default)]
    pub field_service_orders: Vec<tcraft_projects::FieldServiceOrder>,
    #[serde(default)]
    pub signed_documents: Vec<tcraft_projects::SignedDocumentRecord>,
    // Phase 8 — Email & SMS Marketing (`tcraft-marketing`)
    #[serde(default)]
    pub mailing_contacts: Vec<tcraft_marketing::MailingContact>,
    #[serde(default)]
    pub mailing_lists: Vec<tcraft_marketing::MailingList>,
    #[serde(default)]
    pub email_campaigns: Vec<tcraft_marketing::EmailCampaign>,
    #[serde(default)]
    pub sms_campaigns: Vec<tcraft_marketing::SmsCampaign>,
    #[serde(default)]
    pub smtp_config: tcraft_marketing::SmtpConfig,
    // Hierarchical Parts, Serialized Stock, Builds & Orders (`tcraft-tcinventory`)
    #[serde(default)]
    pub tcinventory: tcraft_tcinventory::TcInventoryWorkspace,
    // Hierarchical Projects, Gantt/CPM, Costing & Agile (`tcraft-tcproject`)
    #[serde(default)]
    pub tcproject: tcraft_tcproject::TcProjectWorkspace,
    // Accounting / Statutory Parity Collections (`tcraft-acct-parity`)
    #[serde(default)]
    pub voucher_classes: Vec<tcraft_acct_parity::VoucherClass>,
    #[serde(default)]
    pub erp_scenarios: Vec<tcraft_acct_parity::ErpScenario>,
    #[serde(default)]
    pub cost_categories: Vec<tcraft_acct_parity::CostCategory>,
    #[serde(default)]
    pub cost_centre_classes: Vec<tcraft_acct_parity::CostCentreClass>,
    #[serde(default)]
    pub pay_heads: Vec<tcraft_acct_parity::PayHead>,
    #[serde(default)]
    pub cheque_print_configs: Vec<tcraft_acct_parity::ChequePrintConfig>,
    #[serde(default)]
    pub invoice_branding: InvoiceBrandingConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InvoiceBrandingConfig {
    pub logo_png_path: String,
    pub watermark_text: String,
    pub font_family: String,
    pub accent_hex: String,
    pub show_prev_curr_balance: bool,
    pub terms_and_conditions: String,
    pub dsc_pfx_path: String,
    pub dsc_signer_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetEntry {
    pub id: String,
    pub name: String,
    pub target_ledger_or_group: String,
    pub period: String,
    pub budgeted_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TdsTcsEntry {
    pub id: String,
    pub date: String,
    pub party_name: String,
    pub pan: String,
    pub section: String,
    pub nature: String,
    pub gross_amount: Decimal,
    pub rate_pct: Decimal,
    pub tax_amount: Decimal,
    pub is_tcs: bool,
    pub settled: bool,
    #[serde(default)]
    pub challan_no: String,
    #[serde(default)]
    pub bsr_code: String,
    #[serde(default)]
    pub challan_date: String,
    #[serde(default)]
    pub sec_197_ldc_cert_no: String,
    #[serde(default)]
    pub sec_197_ldc_rate_pct: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockBatch {
    pub id: String,
    pub stock_item_id: String,
    pub batch_no: String,
    pub godown: String,
    pub qty: Decimal,
    pub mfg_date: String,
    pub expiry_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecord {
    pub id: String,
    pub employee_id: String,
    pub month: String, // YYYY-MM
    pub days_present: Decimal,
    pub overtime_hours: Decimal,
    pub advance_recovery: Decimal,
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
    pub capacity_tons: Decimal,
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
    pub actual_weight: Decimal,
    pub charged_weight: Decimal,
    pub freight_amount: Decimal,
    pub hamali_loading: Decimal,
    pub other_charges: Decimal,
    pub total_freight: Decimal,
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
    pub hire_payable: Decimal,
    pub diesel_expense: Decimal,
    pub toll_parking: Decimal,
    pub loading_unloading: Decimal,
    pub advance_paid: Decimal,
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
    #[serde(alias = "classic_audit")]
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
    pub opening_balance: Decimal,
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
    ClassicGoodsInvoice,
    ClassicServicesInvoice,
}

impl InvoiceTemplate {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ClassicTaxInvoice => "Classic Tax Invoice (TCraft Standard)",
            Self::ModernMinimal => "Modern Minimal (Clean Indigo)",
            Self::CompactPos => "Compact / POS Receipt",
            Self::DetailedGstEInvoice => "Detailed GST & e-Invoice (IRN + HSN)",
            Self::ClassicGoodsInvoice => "Tcraft Goods Tax Invoice (Blue & Cream)",
            Self::ClassicServicesInvoice => "Tcraft Services Tax Invoice (Blue & Cream)",
        }
    }
    #[allow(dead_code)]
    pub fn all() -> &'static [Self] {
        &[
            Self::ClassicTaxInvoice,
            Self::ModernMinimal,
            Self::CompactPos,
            Self::DetailedGstEInvoice,
            Self::ClassicGoodsInvoice,
            Self::ClassicServicesInvoice,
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
    pub opening_balance: Decimal,
    pub opening_drcr: DrCr,
    pub gstin: String,
    pub state: String,
    pub state_code: String,
    pub pan: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    pub credit_limit: Decimal,
    pub gst_rate: Decimal,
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
    pub rate_per_base: Decimal,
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
    pub gst_rate: Decimal,
    pub cess_rate: Decimal,
    pub opening_qty: Decimal,
    pub opening_rate: Decimal,
    pub standard_selling_price: Decimal,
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
    pub monthly_basic: Decimal,
    #[serde(default)]
    pub hra: Decimal,
    #[serde(default)]
    pub conveyance: Decimal,
    #[serde(default)]
    pub pf_applicable: bool,
    #[serde(default)]
    pub esi_applicable: bool,
    #[serde(default)]
    pub pt_applicable: bool,
    #[serde(default)]
    pub tds_monthly: Decimal,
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
    PurchaseOrder,        // Ctrl+F9
    Payroll,              // Ctrl+F4
    ReversingJournal,     // F10
    Memorandum,           // Ctrl+F10
    ManufacturingJournal, // Alt+F11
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
            Self::ReversingJournal => "Reversing Journal",
            Self::Memorandum => "Memorandum",
            Self::ManufacturingJournal => "Manufacturing Journal",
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
            Self::ReversingJournal => "F10",
            Self::Memorandum => "Ctrl+F10",
            Self::ManufacturingJournal => "Alt+F11",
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
            | Self::Purchase
            | Self::ReversingJournal
            | Self::Memorandum => "Accounting",
            Self::RejectionOut
            | Self::RejectionIn
            | Self::StockJournal
            | Self::PhysicalStock
            | Self::DeliveryNote
            | Self::ReceiptNote
            | Self::ManufacturingJournal => "Inventory",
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
            Self::ReversingJournal,
            Self::Memorandum,
            Self::ManufacturingJournal,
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
                | Self::ManufacturingJournal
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
    pub amount: Decimal,
    pub drcr: DrCr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherLedgerEntry {
    pub ledger_id: String,
    pub drcr: DrCr,
    pub amount: Decimal,
    pub cost_centre: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherItemLine {
    pub stock_item_id: String,
    pub description: String,
    pub hsn_sac: String,
    pub godown: String,
    pub qty: Decimal,
    pub unit: String,
    pub rate: Decimal,
    pub discount_pct: Decimal,
    pub taxable_value: Decimal,
    pub gst_rate: Decimal,
    pub cgst: Decimal,
    pub sgst: Decimal,
    pub igst: Decimal,
    pub cess: Decimal,
    pub total: Decimal,
    #[serde(default)]
    pub actual_qty: Option<Decimal>,
    #[serde(default)]
    pub dest_godown: String,
    #[serde(default)]
    pub is_mrp_inclusive: bool,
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
    pub total_taxable: Decimal,
    pub total_cgst: Decimal,
    pub total_sgst: Decimal,
    pub total_igst: Decimal,
    pub total_cess: Decimal,
    pub grand_total: Decimal,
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
    pub round_off: Decimal,
    #[serde(default)]
    pub is_proforma: bool,
    #[serde(default)]
    pub allow_zero_valued: bool,
    #[serde(default)]
    pub gstin_id: Option<String>,
    #[serde(default)]
    pub original_invoice_no: String,
    #[serde(default)]
    pub original_invoice_date: String,
    #[serde(default)]
    pub cdnr_reason_code: String,
    #[serde(default)]
    pub is_advance_receipt_11a: bool,
    #[serde(default)]
    pub is_advance_adjusted_11b: bool,
    #[serde(default)]
    pub eco_sec_9_5_gstin: String,
    #[serde(default)]
    pub reversed_voucher_id: Option<String>,
    #[serde(default)]
    pub reversal_voucher_id: Option<String>,
    #[serde(default)]
    pub payment_term_id: Option<String>,
    #[serde(default)]
    pub fiscal_position_id: Option<String>,
    #[serde(default)]
    pub payment_link_url: Option<String>,
    #[serde(default)]
    pub payment_provider_ref: Option<String>,
    #[serde(default)]
    pub analytic_distributions: Vec<tcraft_accounting::AnalyticDistribution>,
}

impl Default for Voucher {
    fn default() -> Self {
        Self {
            id: String::new(),
            voucher_type: VoucherType::Journal,
            voucher_number: String::new(),
            date: String::new(),
            mode: VoucherMode::AccountingInvoice,
            party_ledger_id: String::new(),
            sales_or_purchase_ledger_id: String::new(),
            place_of_supply: String::new(),
            place_of_supply_code: String::new(),
            reverse_charge: false,
            is_post_dated: false,
            is_optional: false,
            is_cancelled: false,
            entries: Vec::new(),
            items: Vec::new(),
            total_taxable: Decimal::ZERO,
            total_cgst: Decimal::ZERO,
            total_sgst: Decimal::ZERO,
            total_igst: Decimal::ZERO,
            total_cess: Decimal::ZERO,
            grand_total: Decimal::ZERO,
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
            bank_tx_type: BankTransactionType::default(),
            round_off: Decimal::ZERO,
            is_proforma: false,
            allow_zero_valued: false,
            gstin_id: None,
            original_invoice_no: String::new(),
            original_invoice_date: String::new(),
            cdnr_reason_code: String::new(),
            is_advance_receipt_11a: false,
            is_advance_adjusted_11b: false,
            eco_sec_9_5_gstin: String::new(),
            reversed_voucher_id: None,
            reversal_voucher_id: None,
            payment_term_id: None,
            fiscal_position_id: None,
            payment_link_url: None,
            payment_provider_ref: None,
            analytic_distributions: Vec::new(),
        }
    }
}

static UNIQUE_ID_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn next_unique_id(prefix: &str) -> String {
    let seq = UNIQUE_ID_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let ts = chrono::Utc::now().timestamp_millis();
    format!("{prefix}_{ts}_{seq}")
}

impl Voucher {
    pub fn new_empty(voucher_type: VoucherType, date: &str) -> Self {
        Self {
            id: next_unique_id("v"),
            voucher_type,
            date: date.to_string(),
            ..Default::default()
        }
    }
}

fn default_edit_log_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditLogEntry {
    pub timestamp: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub summary: String,
    pub user: String,
    #[serde(default = "default_edit_log_version")]
    pub version: u32,
    #[serde(default)]
    pub before_snapshot: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub after_snapshot: std::collections::BTreeMap<String, String>,
}
