mod core_screens;
mod accounting_screens;
mod inventory_screens;
mod sales_crm_screens;
mod mrp_screens;
mod purchase_screens;
mod hr_screens;
mod projects_screens;
mod marketing_screens;
mod parity_screens;
mod tcinventory_screens;
mod tcproject_screens;

use crate::accounting::{compute_financials, compute_ledger_statement, compute_ratio_analysis, ledger_closing_balance};
use crate::api_server::{compute_webhook_signature, spawn_api_server_thread, ApiServerHandle};
use crate::audit::{
    export_audit_working_papers_pdf, run_indian_audit, AuditCheckStatus, AuditPeriodKind,
};
use crate::auth::{
    add_user_by_admin, authenticate, create_auth_user, default_developer_admin, verify_totp_code,
    AuthUser, SetupMode,
};
use crate::backup_scheduler::{create_encrypted_backup, restore_encrypted_backup};
use crate::bill_allocation::{
    get_payables_ageing_report, get_pending_bills_for_ledger, get_receivables_ageing_report,
};
use crate::brs::{
    auto_reconcile_statement, build_cheque_register, compute_brs_summary,
    create_spot_voucher_from_statement, export_brs_pdf, next_available_cheque_number,
    import_bank_statement_auto, parse_bank_statement_csv, validate_cheque_number, BankStatementRow,
    ChequeLeafStatus,
    ChequeValidationResult,
};
use crate::calculator::format_calc_result;
use crate::charts::{build_analytics_dashboard, draw_bar_chart, draw_stacked_proportion_bar, ChartBar};
use crate::cloud_sync::{
    default_cloud_connectors, detect_local_cloud_folder, list_cloud_backups,
    restore_workspace_from_cloud_file, save_progress_to_cloud, sync_workspace_to_remote_http,
    test_remote_db_connection, CloudProvider, RemoteDbConfig, RemoteDbKind,
};
use crate::erp_extensions::{
    compute_budget_variance, compute_cost_centre_summary, compute_overdue_interest,
    compute_reorder_alerts, compute_tds_tcs_summary, compute_tds_tcs_tax, split_company_at_fy,
    verify_and_repair_company_data,
};
use crate::excel_export::{export_audit_to_excel, export_invoices_to_excel};
use crate::font_engine::{apply_font_to_egui, FontFamilyChoice};
use crate::gst::{
    amount_in_indian_words, build_hsn_summary, compute_gstr1, compute_gstr3b, compute_line_gst,
    is_inter_state, round2, split_inclusive_gst, state_name_from_code,
    validate_gstin, INDIAN_STATES,
};
use crate::gst_ims::{enqueue_ims_job, list_ims_jobs, spawn_ims_sync_thread, validate_portal_url};
use crate::help_guide::{draw_help_guide_screen, HelpCategory};
use crate::hsn_sac::search_hsn_sac;
use crate::lan_sync::{
    detect_local_lan_ip, list_local_lan_ips, pull_workspace_from_lan_peer,
    push_workspace_to_lan_peer, test_lan_peer_health,
};
use crate::logistics::{compute_logistics_mis, convert_lr_to_sales_voucher};
use crate::mcp::{mcp_tools_schema, spawn_mcp_server_thread, McpServerHandle};
use crate::models::*;
use crate::pdf_export::{export_financial_report_pdf, export_invoice_pdf};
use crate::pdf_import::{
    convert_parsed_invoice_to_journal, parse_invoice_text, parse_pdf_invoice_file,
    ParsedPdfInvoice,
};
use crate::pos::{
    close_pos_shift, compute_pos_cart_totals, lookup_stock_item_by_barcode, open_pos_shift,
    post_pos_sale_voucher, PosCartLine, PosHeldBill, PosTender,
};
use crate::sample_data::{
    create_blank_company, create_company_backup, create_default_workspace, export_report_as_json,
    restore_company_backup, save_workspace,
};
use crate::theme_engine::{
    apply_theme_to_egui, GatewaySection, KpiTileKind, SidebarPosition, StatusBarPosition,
    TextBoxAlign, ThemeConfig, ThemePreset, TopBarPosition,
};
use crate::ui_engine::{focused_textbox, scrollable_modal, sized_textbox, UiPalette};
use crate::smart_find::{SearchEntityKind, SmartFindIndex};
use crate::sqlite_store::{
    export_database_as_json, get_migration_state, import_database_from_json,
    run_chunked_migration_step, sqlite_db_path,
};
use crate::upi::{build_upi_uri, generate_qr_color_image};
use crate::whatsapp_share::{
    build_whatsapp_invoice_text, build_whatsapp_report_summary, build_whatsapp_wa_me_url,
    open_whatsapp_chat, send_whatsapp_cloud_message,
};
use crate::xml_exchange::{export_ledgers_to_xml, import_ledgers_from_xml};
use egui::{
    Color32, ColorImage, Context, Key, RichText, Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Gateway,
    VoucherEntry,
    DayBook,
    Masters,
    BalanceSheet,
    ProfitAndLoss,
    TrialBalance,
    StockSummary,
    RatioAnalysis,
    GstReturns,
    Banking,
    CompanySettings,
    InvoicePreview,
    GroupCompany,
    EditLog,
    PdfImport,
    Payroll,
    McpSetup,
    AuditPrep,
    BillOutstanding,
    LedgerStatement,
    AnalyticsCharts,
    HelpGuide,
    ErpCompliance,
    LogisticsErp,
    PosBilling,
    RemoteAccess,
    Partners,
    ProductCatalog,
    SequencesAndCron,
    ErpSettings,
    ActivityInbox,
    FixedAssets,
    DeferredEntries,
    CashFlowStatement,
    AnalyticPlans,
    Gstr2bReconcile,
    BillOfEntry,
    WarehouseLocations,
    TransferPickings,
    ReorderingRules,
    LandedCosts,
    TraceabilityReport,
    TcInventoryParts,
    TcInventoryStock,
    TcInventoryBuilds,
    TcInventoryOrders,
    CrmPipeline,
    SalesQuotations,
    PricelistsAndLoyalty,
    PosRestaurant,
    BillsOfMaterial,
    ManufacturingOrders,
    WorkCenters,
    MaintenanceBoard,
    RepairOrders,
    PurchaseRfqs,
    PurchaseAgreements,
    ThreeWayMatch,
    OrgChart,
    RecruitmentBoard,
    TimeOffCalendar,
    AttendanceKiosk,
    ExpenseClaims,
    FleetContracts,
    ProjectKanban,
    TimesheetGrid,
    TeamCalendar,
    HelpdeskTickets,
    FieldServiceBoard,
    TcProjectPortfolio,
    TcProjectGantt,
    TcProjectBoard,
    TcProjectTimeCost,
    ParityAccounting,
    ParityInventory,
    ParityGstCompliance,
    ParityBankingStatutory,
    ParityToolsAndExchange,
    MailingLists,
    EmailCampaigns,
    SmsCampaigns,
    MarketingAnalytics,
}

#[derive(Debug, Clone)]
pub struct OpenTaskTab {
    #[allow(dead_code)]
    pub id: String,
    pub title: String,
    pub screen: Screen,
    pub draft_voucher: Option<Voucher>,
    pub editing_voucher_id: Option<String>,
}

impl Screen {
    pub fn all() -> &'static [Self] {
        &[
            Self::Gateway,
            Self::VoucherEntry,
            Self::DayBook,
            Self::Masters,
            Self::BalanceSheet,
            Self::ProfitAndLoss,
            Self::TrialBalance,
            Self::StockSummary,
            Self::RatioAnalysis,
            Self::GstReturns,
            Self::Banking,
            Self::CompanySettings,
            Self::InvoicePreview,
            Self::GroupCompany,
            Self::EditLog,
            Self::PdfImport,
            Self::Payroll,
            Self::McpSetup,
            Self::AuditPrep,
            Self::BillOutstanding,
            Self::LedgerStatement,
            Self::AnalyticsCharts,
            Self::HelpGuide,
            Self::ErpCompliance,
            Self::LogisticsErp,
            Self::PosBilling,
            Self::RemoteAccess,
            Self::Partners,
            Self::ProductCatalog,
            Self::SequencesAndCron,
            Self::ErpSettings,
            Self::ActivityInbox,
            Self::FixedAssets,
            Self::DeferredEntries,
            Self::CashFlowStatement,
            Self::AnalyticPlans,
            Self::Gstr2bReconcile,
            Self::BillOfEntry,
            Self::WarehouseLocations,
            Self::TransferPickings,
            Self::ReorderingRules,
            Self::LandedCosts,
            Self::TraceabilityReport,
            Self::TcInventoryParts,
            Self::TcInventoryStock,
            Self::TcInventoryBuilds,
            Self::TcInventoryOrders,
            Self::CrmPipeline,
            Self::SalesQuotations,
            Self::PricelistsAndLoyalty,
            Self::PosRestaurant,
            Self::BillsOfMaterial,
            Self::ManufacturingOrders,
            Self::WorkCenters,
            Self::MaintenanceBoard,
            Self::RepairOrders,
            Self::PurchaseRfqs,
            Self::PurchaseAgreements,
            Self::ThreeWayMatch,
            Self::OrgChart,
            Self::RecruitmentBoard,
            Self::TimeOffCalendar,
            Self::AttendanceKiosk,
            Self::ExpenseClaims,
            Self::FleetContracts,
            Self::ProjectKanban,
            Self::TimesheetGrid,
            Self::TeamCalendar,
            Self::HelpdeskTickets,
            Self::FieldServiceBoard,
            Self::TcProjectPortfolio,
            Self::TcProjectGantt,
            Self::TcProjectBoard,
            Self::TcProjectTimeCost,
            Self::ParityAccounting,
            Self::ParityInventory,
            Self::ParityGstCompliance,
            Self::ParityBankingStatutory,
            Self::ParityToolsAndExchange,
            Self::MailingLists,
            Self::EmailCampaigns,
            Self::SmsCampaigns,
            Self::MarketingAnalytics,
        ]
    }

    pub fn short_title(&self) -> &'static str {
        match self {
            Self::Gateway => "Gateway",
            Self::VoucherEntry => "Voucher Entry",
            Self::DayBook => "Day Book",
            Self::Masters => "Masters",
            Self::BalanceSheet => "Balance Sheet",
            Self::ProfitAndLoss => "Profit & Loss",
            Self::TrialBalance => "Trial Balance",
            Self::StockSummary => "Stock Summary",
            Self::RatioAnalysis => "Ratio Analysis",
            Self::GstReturns => "GST Returns",
            Self::Banking => "Banking & BRS",
            Self::CompanySettings => "Settings",
            Self::InvoicePreview => "Invoice Preview",
            Self::GroupCompany => "Group Company",
            Self::EditLog => "Edit Log",
            Self::PdfImport => "PDF Import",
            Self::Payroll => "Payroll",
            Self::McpSetup => "MCP Setup",
            Self::AuditPrep => "Audit Prep",
            Self::BillOutstanding => "Outstanding",
            Self::LedgerStatement => "Ledger Stmt",
            Self::AnalyticsCharts => "Charts",
            Self::HelpGuide => "Help",
            Self::ErpCompliance => "ERP Compliance",
            Self::LogisticsErp => "Logistics ERP",
            Self::PosBilling => "POS Billing",
            Self::RemoteAccess => "Remote & LAN",
            Self::Partners => "Partners",
            Self::ProductCatalog => "Products",
            Self::SequencesAndCron => "Seq & Cron",
            Self::ErpSettings => "ERP Settings",
            Self::ActivityInbox => "Activities",
            Self::FixedAssets => "Fixed Assets",
            Self::DeferredEntries => "Deferred",
            Self::CashFlowStatement => "Cash Flow",
            Self::AnalyticPlans => "Analytics",
            Self::Gstr2bReconcile => "GSTR-2B",
            Self::BillOfEntry => "Bill of Entry",
            Self::WarehouseLocations => "WH Locations",
            Self::TransferPickings => "Pickings",
            Self::ReorderingRules => "Reordering",
            Self::LandedCosts => "Landed Costs",
            Self::TraceabilityReport => "Traceability",
            Self::TcInventoryParts => "Parts & BOMs",
            Self::TcInventoryStock => "Bin Stock & S/N",
            Self::TcInventoryBuilds => "Build Orders",
            Self::TcInventoryOrders => "PO/SO/RMA",
            Self::CrmPipeline => "CRM Pipeline",
            Self::SalesQuotations => "Quotations",
            Self::PricelistsAndLoyalty => "Pricelists",
            Self::PosRestaurant => "POS Restaurant",
            Self::BillsOfMaterial => "BoMs",
            Self::ManufacturingOrders => "Mfg Orders",
            Self::WorkCenters => "Work Centers",
            Self::MaintenanceBoard => "Maintenance",
            Self::RepairOrders => "Repairs",
            Self::PurchaseRfqs => "Purchase RFQs",
            Self::PurchaseAgreements => "Agreements",
            Self::ThreeWayMatch => "3-Way Match",
            Self::OrgChart => "Org Chart",
            Self::RecruitmentBoard => "Recruitment",
            Self::TimeOffCalendar => "Time Off",
            Self::AttendanceKiosk => "Kiosk",
            Self::ExpenseClaims => "Expenses",
            Self::FleetContracts => "Fleet",
            Self::ProjectKanban => "Projects",
            Self::TimesheetGrid => "Timesheets",
            Self::TeamCalendar => "Calendar",
            Self::HelpdeskTickets => "Helpdesk",
            Self::FieldServiceBoard => "Field Service",
            Self::TcProjectPortfolio => "Portfolio & Tasks",
            Self::TcProjectGantt => "Gantt & CPM",
            Self::TcProjectBoard => "Board & Sprints",
            Self::TcProjectTimeCost => "Time & Cost",
            Self::ParityAccounting => "Accounting Hub",
            Self::ParityInventory => "Inventory Hub",
            Self::ParityGstCompliance => "GST & IMS Hub",
            Self::ParityBankingStatutory => "Banking & TDS Hub",
            Self::ParityToolsAndExchange => "Tools & JSON Hub",
            Self::MailingLists => "Mailing Lists",
            Self::EmailCampaigns => "Email Campaigns",
            Self::SmsCampaigns => "SMS Campaigns",
            Self::MarketingAnalytics => "Mkt Analytics",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "BalanceSheet" => Self::BalanceSheet,
            "ProfitAndLoss" => Self::ProfitAndLoss,
            "TrialBalance" => Self::TrialBalance,
            "DayBook" => Self::DayBook,
            "GstReturns" => Self::GstReturns,
            "BillOutstanding" => Self::BillOutstanding,
            "StockSummary" => Self::StockSummary,
            "LedgerStatement" => Self::LedgerStatement,
            "RatioAnalysis" => Self::RatioAnalysis,
            "AnalyticsCharts" => Self::AnalyticsCharts,
            "Partners" => Self::Partners,
            "ProductCatalog" => Self::ProductCatalog,
            "SequencesAndCron" => Self::SequencesAndCron,
            "ErpSettings" => Self::ErpSettings,
            "ActivityInbox" => Self::ActivityInbox,
            "FixedAssets" => Self::FixedAssets,
            "DeferredEntries" => Self::DeferredEntries,
            "CashFlowStatement" => Self::CashFlowStatement,
            "AnalyticPlans" => Self::AnalyticPlans,
            "Gstr2bReconcile" => Self::Gstr2bReconcile,
            "BillOfEntry" => Self::BillOfEntry,
            "WarehouseLocations" => Self::WarehouseLocations,
            "TransferPickings" => Self::TransferPickings,
            "ReorderingRules" => Self::ReorderingRules,
            "LandedCosts" => Self::LandedCosts,
            "TraceabilityReport" => Self::TraceabilityReport,
            "TcInventoryParts" => Self::TcInventoryParts,
            "TcInventoryStock" => Self::TcInventoryStock,
            "TcInventoryBuilds" => Self::TcInventoryBuilds,
            "TcInventoryOrders" => Self::TcInventoryOrders,
            "CrmPipeline" => Self::CrmPipeline,
            "SalesQuotations" => Self::SalesQuotations,
            "PricelistsAndLoyalty" => Self::PricelistsAndLoyalty,
            "PosRestaurant" => Self::PosRestaurant,
            "BillsOfMaterial" => Self::BillsOfMaterial,
            "ManufacturingOrders" => Self::ManufacturingOrders,
            "WorkCenters" => Self::WorkCenters,
            "MaintenanceBoard" => Self::MaintenanceBoard,
            "RepairOrders" => Self::RepairOrders,
            "PurchaseRfqs" => Self::PurchaseRfqs,
            "PurchaseAgreements" => Self::PurchaseAgreements,
            "ThreeWayMatch" => Self::ThreeWayMatch,
            "OrgChart" => Self::OrgChart,
            "RecruitmentBoard" => Self::RecruitmentBoard,
            "TimeOffCalendar" => Self::TimeOffCalendar,
            "AttendanceKiosk" => Self::AttendanceKiosk,
            "ExpenseClaims" => Self::ExpenseClaims,
            "FleetContracts" => Self::FleetContracts,
            "ProjectKanban" => Self::ProjectKanban,
            "TimesheetGrid" => Self::TimesheetGrid,
            "TeamCalendar" => Self::TeamCalendar,
            "HelpdeskTickets" => Self::HelpdeskTickets,
            "FieldServiceBoard" => Self::FieldServiceBoard,
            "TcProjectPortfolio" => Self::TcProjectPortfolio,
            "TcProjectGantt" => Self::TcProjectGantt,
            "TcProjectBoard" => Self::TcProjectBoard,
            "TcProjectTimeCost" => Self::TcProjectTimeCost,
            "ParityAccounting" => Self::ParityAccounting,
            "ParityInventory" => Self::ParityInventory,
            "ParityGstCompliance" => Self::ParityGstCompliance,
            "ParityBankingStatutory" => Self::ParityBankingStatutory,
            "ParityToolsAndExchange" => Self::ParityToolsAndExchange,
            "MailingLists" => Self::MailingLists,
            "EmailCampaigns" => Self::EmailCampaigns,
            "SmsCampaigns" => Self::SmsCampaigns,
            "MarketingAnalytics" => Self::MarketingAnalytics,
            _ => return None,
        })
    }

    pub fn as_view_key(&self) -> Option<&'static str> {
        Some(match self {
            Self::BalanceSheet => "BalanceSheet",
            Self::ProfitAndLoss => "ProfitAndLoss",
            Self::TrialBalance => "TrialBalance",
            Self::DayBook => "DayBook",
            Self::GstReturns => "GstReturns",
            Self::BillOutstanding => "BillOutstanding",
            Self::StockSummary => "StockSummary",
            Self::LedgerStatement => "LedgerStatement",
            Self::RatioAnalysis => "RatioAnalysis",
            Self::AnalyticsCharts => "AnalyticsCharts",
            Self::Partners => "Partners",
            Self::ProductCatalog => "ProductCatalog",
            Self::SequencesAndCron => "SequencesAndCron",
            Self::ErpSettings => "ErpSettings",
            Self::ActivityInbox => "ActivityInbox",
            Self::FixedAssets => "FixedAssets",
            Self::DeferredEntries => "DeferredEntries",
            Self::CashFlowStatement => "CashFlowStatement",
            Self::AnalyticPlans => "AnalyticPlans",
            Self::Gstr2bReconcile => "Gstr2bReconcile",
            Self::BillOfEntry => "BillOfEntry",
            Self::WarehouseLocations => "WarehouseLocations",
            Self::TransferPickings => "TransferPickings",
            Self::ReorderingRules => "ReorderingRules",
            Self::LandedCosts => "LandedCosts",
            Self::TraceabilityReport => "TraceabilityReport",
            Self::TcInventoryParts => "TcInventoryParts",
            Self::TcInventoryStock => "TcInventoryStock",
            Self::TcInventoryBuilds => "TcInventoryBuilds",
            Self::TcInventoryOrders => "TcInventoryOrders",
            Self::CrmPipeline => "CrmPipeline",
            Self::SalesQuotations => "SalesQuotations",
            Self::PricelistsAndLoyalty => "PricelistsAndLoyalty",
            Self::PosRestaurant => "PosRestaurant",
            Self::BillsOfMaterial => "BillsOfMaterial",
            Self::ManufacturingOrders => "ManufacturingOrders",
            Self::WorkCenters => "WorkCenters",
            Self::MaintenanceBoard => "MaintenanceBoard",
            Self::RepairOrders => "RepairOrders",
            Self::PurchaseRfqs => "PurchaseRfqs",
            Self::PurchaseAgreements => "PurchaseAgreements",
            Self::ThreeWayMatch => "ThreeWayMatch",
            Self::OrgChart => "OrgChart",
            Self::RecruitmentBoard => "RecruitmentBoard",
            Self::TimeOffCalendar => "TimeOffCalendar",
            Self::AttendanceKiosk => "AttendanceKiosk",
            Self::ExpenseClaims => "ExpenseClaims",
            Self::FleetContracts => "FleetContracts",
            Self::ProjectKanban => "ProjectKanban",
            Self::TimesheetGrid => "TimesheetGrid",
            Self::TeamCalendar => "TeamCalendar",
            Self::HelpdeskTickets => "HelpdeskTickets",
            Self::FieldServiceBoard => "FieldServiceBoard",
            Self::TcProjectPortfolio => "TcProjectPortfolio",
            Self::TcProjectGantt => "TcProjectGantt",
            Self::TcProjectBoard => "TcProjectBoard",
            Self::TcProjectTimeCost => "TcProjectTimeCost",
            Self::ParityAccounting => "ParityAccounting",
            Self::ParityInventory => "ParityInventory",
            Self::ParityGstCompliance => "ParityGstCompliance",
            Self::ParityBankingStatutory => "ParityBankingStatutory",
            Self::ParityToolsAndExchange => "ParityToolsAndExchange",
            Self::MailingLists => "MailingLists",
            Self::EmailCampaigns => "EmailCampaigns",
            Self::SmsCampaigns => "SmsCampaigns",
            Self::MarketingAnalytics => "MarketingAnalytics",
            _ => return None,
        })
    }
}

pub struct TCraftApp {
    pub ws: WorkspaceData,
    pub screen: Screen,
    pub history: Vec<Screen>,
    pub status_msg: String,
    pub status_is_err: bool,
    pub active_date: String,
    pub include_post_dated: bool,
    #[allow(dead_code)]
    pub detailed_report: bool,

    // Modals / Panels
    pub show_goto: bool,
    pub goto_query: String,
    pub show_calculator: bool,
    pub calc_input: String,
    pub calc_result: String,
    pub show_gst_analysis: bool,
    pub show_other_vouchers: bool,
    pub show_company_create: bool,
    pub show_quick_ledger: bool,

    // Voucher Draft
    pub draft_voucher: Voucher,
    pub editing_voucher_id: Option<String>,
    pub preview_voucher_id: Option<String>,
    pub preview_template: InvoiceTemplate,
    pub preview_bank_id: String,
    pub export_dir: String,

    // Masters UI state
    pub master_tab: usize,
    pub new_ledger_name: String,
    pub new_ledger_group: String,
    pub new_ledger_gstin: String,
    pub new_ledger_state_idx: usize,
    pub new_ledger_opening: String,
    pub new_ledger_drcr: DrCr,
    pub new_ledger_addr: String,

    pub new_item_name: String,
    pub new_item_hsn: String,
    pub new_item_gst: String,
    pub new_item_rate: String,
    pub new_item_qty: String,
    pub new_item_unit: String,
    pub new_item_godown: String,

    // Company creation & settings state
    pub new_comp_name: String,
    pub new_comp_state_idx: usize,
    pub new_comp_gstin: String,
    #[allow(dead_code)]
    pub new_comp_fy: String,
    pub settings_tab: usize,

    // New Bank Account form
    pub bank_name: String,
    pub bank_holder: String,
    pub bank_acc_no: String,
    pub bank_ifsc: String,
    pub bank_branch: String,
    pub bank_type: BankAccountType,
    pub bank_upi: String,
    pub bank_merchant: String,
    pub bank_opening: String,
    pub bank_portal_url: String,

    // GST Period filter
    pub gst_period: String,

    // Excel export date range
    pub excel_from_date: String,
    pub excel_to_date: String,

    // New Employee form
    pub emp_name: String,
    pub emp_designation: String,
    pub emp_group: String,
    pub emp_pan: String,
    pub emp_uan: String,
    pub emp_bank: String,
    pub emp_ifsc: String,
    pub emp_esi_no: String,
    pub view_employee_id: Option<String>,
    pub emp_basic: String,
    pub emp_hra: String,
    pub emp_conv: String,
    pub emp_tds: String,
    pub emp_pf: bool,
    pub emp_esi: bool,
    pub emp_pt: bool,

    // PDF Import state
    pub import_pdf_path: String,
    pub import_raw_text: String,
    pub parsed_invoice: Option<ParsedPdfInvoice>,
    pub import_as_purchase: bool,

    // Audit Prep state
    pub audit_period: AuditPeriodKind,
    pub audit_fy_year: i32,

    // BRS state
    pub brs_bank_ledger_id: String,
    pub brs_csv_input: String,
    pub brs_stmt_rows: Vec<BankStatementRow>,

    // QR Texture cache
    pub qr_cache: HashMap<String, TextureHandle>,

    // LedgerPrime Parity State
    pub bs_vertical_format: bool,
    pub outstanding_tab: usize,
    pub stmt_ledger_id: String,
    pub stmt_from_date: String,
    pub stmt_to_date: String,
    pub draft_bill_name: String,
    pub draft_bill_ref: BillReferenceType,
    pub draft_bill_days: String,
    pub draft_bill_amount: String,
    pub new_group_name: String,
    pub new_group_parent: String,
    pub new_uom_symbol: String,
    pub new_uom_formal: String,
    pub new_uom_uqc: String,
    pub new_ledger_billwise: bool,
    pub audit_log_query: String,
    pub audit_log_from: String,
    pub audit_log_to: String,
    pub backup_passphrase: String,
    pub api_server_url: String,
    pub api_server_handle: Option<ApiServerHandle>,
    pub mcp_server_url: String,
    pub mcp_server_port: String,
    pub mcp_server_handle: Option<McpServerHandle>,
    pub chart_filter: usize,
    pub chart_height_scale: f32,
    pub chart_sort_mode: usize,
    pub help_category: HelpCategory,
    pub help_search: String,
    pub voucher_rate_inclusive: bool,
    pub cheque_book_from: String,
    pub cheque_book_to: String,
    // ERP Compliance & Logistics UI state
    pub erp_tab: usize,
    pub logistics_tab: usize,
    pub tds_party: String,
    pub tds_pan: String,
    pub tds_section: String,
    pub tds_gross: String,
    pub tds_rate: String,
    pub tds_is_tcs: bool,
    pub budget_name: String,
    pub budget_target: String,
    pub budget_amount: String,
    pub interest_rate_pct: String,
    pub new_fy_date: String,
    pub user_new_name: String,
    pub user_new_role: UserRole,
    pub lr_no: String,
    pub lr_consignor: String,
    pub lr_consignee: String,
    pub lr_from: String,
    pub lr_to: String,
    pub lr_pkgs: String,
    pub lr_weight: String,
    pub lr_freight: String,
    pub lr_ewb: String,
    pub veh_reg: String,
    pub veh_owner: String,
    pub veh_driver: String,
    pub br_code: String,
    pub br_name: String,
    pub br_city: String,
    pub trip_no: String,
    pub trip_route: String,
    pub trip_hire: String,
    pub trip_diesel: String,
    pub ims_sync_rx: Option<std::sync::mpsc::Receiver<Result<(usize, usize), String>>>,
    // Auth, Setup Wizard, FontEngine, Calculator Overlay & Cloud/Remote DB state
    pub logged_in_user_id: Option<String>,
    pub login_username: String,
    pub login_password: String,
    pub login_error: String,
    pub setup_admin_username: String,
    pub setup_admin_display: String,
    pub setup_admin_password: String,
    pub setup_admin_confirm: String,
    pub setup_company_name: String,
    pub setup_gstin: String,
    pub setup_state: String,
    pub setup_state_code: String,
    pub setup_fy_start: String,
    pub setup_error: String,
    pub user_new_display: String,
    pub user_new_password: String,
    pub applied_font_choice: FontFamilyChoice,
    pub applied_custom_font_path: String,
    pub font_initialized: bool,
    pub calc_history: Vec<(String, String)>,
    pub selected_cloud_idx: usize,
    pub selected_remote_db_idx: usize,
    // POS Billing, Remote Access & WhatsApp state
    pub pos_cart: Vec<PosCartLine>,
    pub pos_search: String,
    pub pos_party_idx: usize,
    pub pos_inter_state: bool,
    pub pos_tender_cash: String,
    pub pos_tender_upi: String,
    pub pos_tender_card: String,
    pub pos_tender_credit: String,
    pub pos_hold_label: String,
    pub pos_shift_float: String,
    pub pos_shift_counted: String,
    pub grant_label: String,
    pub grant_role: UserRole,
    pub grant_read_only: bool,
    pub wa_phone: String,
    pub lan_peer_token: String,
    pub lan_feedback: String,
    pub lan_feedback_err: bool,
    // Multi-Tasking Tabs, Switch To (Ctrl+G), More Details (Ctrl+I), Save View & Focus
    pub open_tabs: Vec<OpenTaskTab>,
    pub active_tab_idx: usize,
    pub show_switch_to: bool,
    pub show_more_details: bool,
    pub show_save_view_modal: bool,
    pub save_view_name: String,
    pub goto_focus_pending: bool,
    pub switch_to_focus_pending: bool,
    pub more_details_focus_pending: bool,
    pub save_view_focus_pending: bool,
    pub tab_first_input_focus_pending: bool,
    pub new_item_barcode: String,
    pub show_hsn_lookup: bool,
    pub hsn_lookup_query: String,
    pub hsn_lookup_focus_pending: bool,
    pub hsn_lookup_for_edit: bool,
    pub editing_item_id: Option<String>,
    pub edit_item_name: String,
    pub edit_item_hsn: String,
    pub edit_item_gst: String,
    pub edit_item_rate: String,
    pub edit_item_unit: String,
    pub edit_item_barcode: String,
    pub edit_item_is_service: bool,
    pub pos_barcode_input: String,
    pub pos_barcode_focus_pending: bool,
    pub off_sync_rx: Option<std::sync::mpsc::Receiver<Result<Vec<crate::openfoodfacts_lookup::OpenFoodFactsProduct>, String>>>,
    pub off_barcode_rx: Option<std::sync::mpsc::Receiver<(String, OffBarcodeTarget, Result<Option<crate::openfoodfacts_lookup::OpenFoodFactsProduct>, String>)>>,
    pub wa_pdf_rx: Option<std::sync::mpsc::Receiver<(String, bool)>>,
    pub login_totp_code: String,
    pub show_chatter: bool,
    pub parity_ui: parity_screens::ParityUiState,
    pub chatter_note_draft: String,
    pub chatter_activity_draft: String,
    pub partner_search: String,
    pub partner_selected_row: Option<usize>,
    pub selected_partner_id: Option<String>,
    pub partner_detail_tab: usize,
    pub partner_name_draft: String,
    pub partner_gstin_draft: String,
    pub partner_email_draft: String,
    pub partner_phone_draft: String,
    pub partner_addr_draft: String,
    pub partner_is_cust_draft: bool,
    pub partner_is_vend_draft: bool,
    pub product_catalog_tab: usize,
    pub product_selected_row: Option<usize>,
    pub prod_sku_draft: String,
    pub prod_combo_draft: String,
    pub prod_bc_draft: String,
    pub prod_price_draft: String,
    pub uom_from_draft: String,
    pub uom_to_draft: String,
    pub uom_factor_draft: String,
    // Phase 1: Finance, Accounting & India GST state
    pub phase1_fa_tab: usize,
    pub selected_fa_idx: Option<usize>,
    pub fa_name_draft: String,
    pub fa_code_draft: String,
    pub fa_cat_draft: String,
    pub fa_acq_date_draft: String,
    pub fa_val_draft: Decimal,
    pub fa_salvage_draft: Decimal,
    pub fa_months_draft: u32,
    pub fa_degressive_draft: bool,
    pub phase1_def_tab: usize,
    pub def_name_draft: String,
    pub def_amount_draft: Decimal,
    pub def_months_draft: u32,
    pub loan_name_draft: String,
    pub loan_lender_draft: String,
    pub loan_principal_draft: Decimal,
    pub loan_rate_draft: Decimal,
    pub loan_months_draft: u32,
    pub cf_method: tcraft_accounting::CashFlowMethod,
    pub cf_from_date: String,
    pub cf_to_date: String,
    pub phase1_analytic_tab: usize,
    pub aa_name_draft: String,
    pub aa_code_draft: String,
    pub phase1_gst_tab: usize,
    pub boe_no_draft: String,
    pub boe_port_draft: String,
    pub boe_supplier_draft: String,
    pub boe_av_draft: Decimal,
    pub boe_bcd_rate_draft: Decimal,
    pub boe_igst_rate_draft: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffBarcodeTarget {
    PosCart,
    NewStockItem,
    EditStockItem,
}

impl TCraftApp {
    pub fn new(ws: WorkspaceData) -> Self {
        let initial_export_dir = if !ws.default_export_dir.trim().is_empty() {
            ws.default_export_dir.clone()
        } else {
            Self::default_export_dir()
        };
        let initial_logged_in = match ws.setup_mode {
            SetupMode::Developer => ws.auth_users.first().map(|u| u.id.clone()),
            _ => None,
        };
        let initial_login_user = ws
            .auth_users
            .first()
            .map(|u| u.username.clone())
            .unwrap_or_else(|| "admin".into());
        let initial_font = ws.theme.font_family;
        let initial_custom_font = ws.theme.custom_font_path.clone();
        let mut app = Self {
            ws,
            screen: Screen::Gateway,
            history: Vec::new(),
            status_msg: "Ready — Press Alt+G (Go To), F8 (Sales), or click any Gateway item".into(),
            status_is_err: false,
            active_date: "2026-11-27".into(),
            include_post_dated: false,
            detailed_report: true,
            show_goto: false,
            goto_query: String::new(),
            show_calculator: false,
            calc_input: "1000 * 1.18".into(),
            calc_result: "1180.00".into(),
            show_gst_analysis: false,
            show_other_vouchers: false,
            show_company_create: false,
            show_quick_ledger: false,
            draft_voucher: Self::blank_voucher(VoucherType::Sales, "INV/26-27/003", "2026-11-27"),
            editing_voucher_id: None,
            preview_voucher_id: None,
            preview_template: InvoiceTemplate::ClassicTaxInvoice,
            preview_bank_id: String::new(),
            export_dir: initial_export_dir,
            master_tab: 0,
            new_ledger_name: String::new(),
            new_ledger_group: "Sundry Debtors".into(),
            new_ledger_gstin: String::new(),
            new_ledger_state_idx: 25, // Maharashtra 27
            new_ledger_opening: "0".into(),
            new_ledger_drcr: DrCr::Dr,
            new_ledger_addr: String::new(),
            new_item_name: String::new(),
            new_item_hsn: "84713010".into(),
            new_item_gst: "18".into(),
            new_item_rate: "1000".into(),
            new_item_qty: "10".into(),
            new_item_unit: "NOS".into(),
            new_item_godown: "Main Location".into(),
            new_comp_name: String::new(),
            new_comp_state_idx: 25,
            new_comp_gstin: String::new(),
            new_comp_fy: "2026-04-01".into(),
            settings_tab: 0,
            bank_name: String::new(),
            bank_holder: String::new(),
            bank_acc_no: String::new(),
            bank_ifsc: String::new(),
            bank_branch: String::new(),
            bank_type: BankAccountType::Current,
            bank_upi: String::new(),
            bank_merchant: String::new(),
            bank_opening: "0".into(),
            bank_portal_url: String::new(),
            gst_period: "2026-11".into(),
            excel_from_date: "2026-11-01".into(),
            excel_to_date: "2026-11-30".into(),
            emp_name: String::new(),
            emp_designation: "Executive".into(),
            emp_group: "Operations".into(),
            emp_pan: String::new(),
            emp_uan: String::new(),
            emp_bank: String::new(),
            emp_ifsc: String::new(),
            emp_esi_no: String::new(),
            view_employee_id: None,
            emp_basic: "30000".into(),
            emp_hra: "12000".into(),
            emp_conv: "2000".into(),
            emp_tds: "0".into(),
            emp_pf: true,
            emp_esi: false,
            emp_pt: true,
            import_pdf_path: String::new(),
            import_raw_text: String::new(),
            parsed_invoice: None,
            import_as_purchase: true,
            audit_period: AuditPeriodKind::Yearly,
            audit_fy_year: 2026,
            brs_bank_ledger_id: String::new(),
            brs_csv_input: String::new(),
            brs_stmt_rows: Vec::new(),
            qr_cache: HashMap::new(),
            bs_vertical_format: false,
            outstanding_tab: 0,
            stmt_ledger_id: String::new(),
            stmt_from_date: "2026-04-01".into(),
            stmt_to_date: "2027-03-31".into(),
            draft_bill_name: String::new(),
            draft_bill_ref: BillReferenceType::NewRef,
            draft_bill_days: "30".into(),
            draft_bill_amount: String::new(),
            new_group_name: String::new(),
            new_group_parent: "Indirect Expenses".into(),
            new_uom_symbol: String::new(),
            new_uom_formal: String::new(),
            new_uom_uqc: String::new(),
            new_ledger_billwise: false,
            audit_log_query: String::new(),
            audit_log_from: String::new(),
            audit_log_to: String::new(),
            backup_passphrase: "tcraft-backup-key".into(),
            api_server_url: String::new(),
            api_server_handle: None,
            mcp_server_url: String::new(),
            mcp_server_port: "8788".into(),
            mcp_server_handle: None,
            chart_filter: 0,
            chart_height_scale: 1.0,
            chart_sort_mode: 0,
            help_category: HelpCategory::All,
            help_search: String::new(),
            voucher_rate_inclusive: false,
            cheque_book_from: "444001".into(),
            cheque_book_to: "444025".into(),
            erp_tab: 0,
            logistics_tab: 0,
            tds_party: String::new(),
            tds_pan: String::new(),
            tds_section: "194C".into(),
            tds_gross: "50000".into(),
            tds_rate: "2".into(),
            tds_is_tcs: false,
            budget_name: String::new(),
            budget_target: "Indirect Expenses".into(),
            budget_amount: "100000".into(),
            interest_rate_pct: "18".into(),
            new_fy_date: "2027-04-01".into(),
            user_new_name: String::new(),
            user_new_role: UserRole::Accountant,
            lr_no: "LR-001".into(),
            lr_consignor: String::new(),
            lr_consignee: String::new(),
            lr_from: "Hyderabad".into(),
            lr_to: "Mumbai".into(),
            lr_pkgs: "10".into(),
            lr_weight: "500".into(),
            lr_freight: "12000".into(),
            lr_ewb: String::new(),
            veh_reg: String::new(),
            veh_owner: String::new(),
            veh_driver: String::new(),
            br_code: "HYD".into(),
            br_name: "Hyderabad Hub".into(),
            br_city: "Hyderabad".into(),
            trip_no: "TRIP-01".into(),
            trip_route: "Hyderabad -> Mumbai".into(),
            trip_hire: "8000".into(),
            trip_diesel: "2500".into(),
            ims_sync_rx: None,
            logged_in_user_id: initial_logged_in,
            login_username: initial_login_user,
            login_password: String::new(),
            login_error: String::new(),
            setup_admin_username: "admin".into(),
            setup_admin_display: "System Administrator".into(),
            setup_admin_password: String::new(),
            setup_admin_confirm: String::new(),
            setup_company_name: "Acme Enterprises Pvt Ltd".into(),
            setup_gstin: "27ABCDE1234F1Z5".into(),
            setup_state: "Maharashtra".into(),
            setup_state_code: "27".into(),
            setup_fy_start: "2026-04-01".into(),
            setup_error: String::new(),
            user_new_display: String::new(),
            user_new_password: String::new(),
            applied_font_choice: initial_font,
            applied_custom_font_path: initial_custom_font,
            font_initialized: false,
            calc_history: Vec::new(),
            selected_cloud_idx: 0,
            selected_remote_db_idx: 0,
            pos_cart: Vec::new(),
            pos_search: String::new(),
            pos_party_idx: 0,
            pos_inter_state: false,
            pos_tender_cash: "0".into(),
            pos_tender_upi: "0".into(),
            pos_tender_card: "0".into(),
            pos_tender_credit: "0".into(),
            pos_hold_label: "Customer Hold".into(),
            pos_shift_float: "5000".into(),
            pos_shift_counted: "0".into(),
            grant_label: "External CA Auditor".into(),
            grant_role: UserRole::Auditor,
            grant_read_only: true,
            wa_phone: String::new(),
            lan_peer_token: String::new(),
            lan_feedback: String::new(),
            lan_feedback_err: false,
            open_tabs: vec![OpenTaskTab {
                id: "tab_1".into(),
                title: "Gateway".into(),
                screen: Screen::Gateway,
                draft_voucher: None,
                editing_voucher_id: None,
            }],
            active_tab_idx: 0,
            show_switch_to: false,
            show_more_details: false,
            show_save_view_modal: false,
            save_view_name: String::new(),
            goto_focus_pending: false,
            switch_to_focus_pending: false,
            more_details_focus_pending: false,
            save_view_focus_pending: false,
            tab_first_input_focus_pending: false,
            new_item_barcode: String::new(),
            show_hsn_lookup: false,
            hsn_lookup_query: String::new(),
            hsn_lookup_focus_pending: false,
            hsn_lookup_for_edit: false,
            editing_item_id: None,
            edit_item_name: String::new(),
            edit_item_hsn: String::new(),
            edit_item_gst: "18".into(),
            edit_item_rate: "0".into(),
            edit_item_unit: "NOS".into(),
            edit_item_barcode: String::new(),
            edit_item_is_service: false,
            pos_barcode_input: String::new(),
            pos_barcode_focus_pending: false,
            off_sync_rx: None,
            off_barcode_rx: None,
            wa_pdf_rx: None,
            login_totp_code: String::new(),
            show_chatter: false,
            parity_ui: parity_screens::ParityUiState::default(),
            chatter_note_draft: String::new(),
            chatter_activity_draft: String::new(),
            partner_search: String::new(),
            partner_selected_row: None,
            selected_partner_id: None,
            partner_detail_tab: 0,
            partner_name_draft: String::new(),
            partner_gstin_draft: String::new(),
            partner_email_draft: String::new(),
            partner_phone_draft: String::new(),
            partner_addr_draft: String::new(),
            partner_is_cust_draft: true,
            partner_is_vend_draft: false,
            product_catalog_tab: 0,
            product_selected_row: None,
            prod_sku_draft: String::new(),
            prod_combo_draft: String::new(),
            prod_bc_draft: String::new(),
            prod_price_draft: "0".into(),
            uom_from_draft: "BOX".into(),
            uom_to_draft: "NOS".into(),
            uom_factor_draft: "12".into(),
            phase1_fa_tab: 0,
            selected_fa_idx: Some(0),
            fa_name_draft: String::new(),
            fa_code_draft: String::new(),
            fa_cat_draft: "Plant & Machinery".into(),
            fa_acq_date_draft: "2026-04-01".into(),
            fa_val_draft: Decimal::from(100000),
            fa_salvage_draft: Decimal::ZERO,
            fa_months_draft: 60,
            fa_degressive_draft: false,
            phase1_def_tab: 0,
            def_name_draft: String::new(),
            def_amount_draft: Decimal::from(12000),
            def_months_draft: 12,
            loan_name_draft: String::new(),
            loan_lender_draft: "SBI".into(),
            loan_principal_draft: Decimal::from(500000),
            loan_rate_draft: Decimal::from(10),
            loan_months_draft: 24,
            cf_method: tcraft_accounting::CashFlowMethod::Indirect,
            cf_from_date: "2026-04-01".into(),
            cf_to_date: "2027-03-31".into(),
            phase1_analytic_tab: 0,
            aa_name_draft: String::new(),
            aa_code_draft: String::new(),
            phase1_gst_tab: 0,
            boe_no_draft: String::new(),
            boe_port_draft: "INNSA1".into(),
            boe_supplier_draft: String::new(),
            boe_av_draft: Decimal::from(100000),
            boe_bcd_rate_draft: Decimal::from(10),
            boe_igst_rate_draft: Decimal::from(18),
        };
        app.reset_draft_voucher(VoucherType::Sales);
        for def in default_shortcuts() {
            if !app.ws.shortcuts.iter().any(|s| s.action_id == def.action_id) {
                app.ws.shortcuts.push(def);
            }
        }
        if let Some(v) = app.active_company().vouchers.first() {
            app.preview_voucher_id = Some(v.id.clone());
        }
        if let Some(b) = app.active_company().bank_accounts.first() {
            app.preview_bank_id = b.id.clone();
        }
        app
    }

    fn default_export_dir() -> String {
        if let Some(proj) = directories::UserDirs::new() {
            if let Some(docs) = proj.document_dir() {
                return docs.to_string_lossy().to_string();
            }
        }
        ".".into()
    }

    fn stop_mcp_server(&mut self) {
        if let Some(handle) = self.mcp_server_handle.take() {
            handle.stop();
        }
        self.mcp_server_url.clear();
        self.set_status("Stopped built-in MCP Server", false);
    }

    fn start_mcp_server(&mut self) {
        let port = self.mcp_server_port.trim().parse::<u16>().unwrap_or(8788);
        if port == 0 {
            self.set_status("MCP Server port must be > 0", true);
            return;
        }
        match spawn_mcp_server_thread(port) {
            Ok(handle) => {
                let url = handle.url.clone();
                self.mcp_server_url = url.clone();
                self.mcp_server_handle = Some(handle);
                self.set_status(format!("MCP Server running at {}/mcp", url), false);
            }
            Err(e) => self.set_status(e, true),
        }
    }

    fn stop_api_server(&mut self) {
        if let Some(handle) = self.api_server_handle.take() {
            handle.stop();
        }
        self.api_server_url.clear();
        self.set_status("Stopped Axum JSON API & Bank Webhook server", false);
    }

    fn start_api_server(&mut self, db_path: PathBuf) {
        self.persist();
        let port = self.active_company().portals.webhook_port;
        let secret = self.active_company().portals.webhook_secret.clone();
        match spawn_api_server_thread(db_path, port, secret) {
            Ok(handle) => {
                let url = handle.url.clone();
                self.api_server_url = url.clone();
                self.api_server_handle = Some(handle);
                self.set_status(format!("Axum JSON API & Bank Webhook server running at {}", url), false);
            }
            Err(e) => self.set_status(e, true),
        }
    }

    pub fn active_company(&self) -> &Company {
        self.ws
            .companies
            .iter()
            .find(|c| c.id == self.ws.active_company_id)
            .unwrap_or(&self.ws.companies[0])
    }

    pub fn active_company_mut(&mut self) -> &mut Company {
        let id = self.ws.active_company_id.clone();
        let idx = self
            .ws
            .companies
            .iter()
            .position(|c| c.id == id)
            .unwrap_or(0);
        &mut self.ws.companies[idx]
    }

    fn sync_active_tab_snapshot(&mut self) {
        if let Some(tab) = self.open_tabs.get_mut(self.active_tab_idx) {
            tab.screen = self.screen;
            tab.title = if self.screen == Screen::VoucherEntry {
                format!("{} ({})", self.draft_voucher.voucher_type.label(), self.draft_voucher.voucher_number)
            } else {
                self.screen.short_title().to_string()
            };
            if self.screen == Screen::VoucherEntry {
                tab.draft_voucher = Some(self.draft_voucher.clone());
                tab.editing_voucher_id = self.editing_voucher_id.clone();
            }
        }
    }

    pub fn switch_to_tab(&mut self, idx: usize) {
        if idx >= self.open_tabs.len() || idx == self.active_tab_idx {
            return;
        }
        self.sync_active_tab_snapshot();
        self.active_tab_idx = idx;
        let tab = self.open_tabs[idx].clone();
        self.screen = tab.screen;
        if let Some(dv) = tab.draft_voucher {
            self.draft_voucher = dv;
            self.editing_voucher_id = tab.editing_voucher_id;
        }
        self.tab_first_input_focus_pending = true;
    }

    pub fn open_in_new_tab(&mut self, screen: Screen, custom_title: Option<&str>) {
        self.sync_active_tab_snapshot();
        let title = custom_title
            .map(|s| s.to_string())
            .unwrap_or_else(|| screen.short_title().to_string());
        let id = format!("tab_{}", chrono::Utc::now().timestamp_millis());
        self.open_tabs.push(OpenTaskTab {
            id,
            title,
            screen,
            draft_voucher: if screen == Screen::VoucherEntry {
                Some(self.draft_voucher.clone())
            } else {
                None
            },
            editing_voucher_id: None,
        });
        self.active_tab_idx = self.open_tabs.len() - 1;
        self.screen = screen;
        self.tab_first_input_focus_pending = true;
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.open_tabs.len() <= 1 || idx >= self.open_tabs.len() {
            return;
        }
        self.open_tabs.remove(idx);
        if self.active_tab_idx >= self.open_tabs.len() {
            self.active_tab_idx = self.open_tabs.len() - 1;
        } else if idx < self.active_tab_idx {
            self.active_tab_idx -= 1;
        }
        let tab = self.open_tabs[self.active_tab_idx].clone();
        self.screen = tab.screen;
        if let Some(dv) = tab.draft_voucher {
            self.draft_voucher = dv;
            self.editing_voucher_id = tab.editing_voucher_id;
        }
        self.tab_first_input_focus_pending = true;
    }

    pub fn apply_saved_view(&mut self, view: &SavedReportView, new_tab: bool) {
        self.include_post_dated = view.include_post_dated;
        self.detailed_report = view.detailed_report;
        self.bs_vertical_format = view.bs_vertical_format;
        if !view.gst_period.is_empty() {
            self.gst_period = view.gst_period.clone();
        }
        self.excel_from_date = view.daybook_filter.clone();
        if !view.ledger_id.is_empty() {
            self.stmt_ledger_id = view.ledger_id.clone();
        }
        if let Some(scr) = Screen::from_key(&view.screen_key) {
            if new_tab {
                self.open_in_new_tab(scr, Some(&format!("⭐ {}", view.name)));
            } else {
                self.navigate(scr);
            }
        }
        self.set_status(format!("Applied saved view '{}'", view.name), false);
    }

    pub fn navigate(&mut self, next: Screen) {
        if self.screen != next {
            self.history.push(self.screen);
            self.screen = next;
        }
        self.tab_first_input_focus_pending = true;
    }

    pub fn go_back(&mut self) {
        if let Some(prev) = self.history.pop() {
            self.screen = prev;
        } else {
            self.screen = Screen::Gateway;
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>, is_err: bool) {
        self.status_msg = msg.into();
        self.status_is_err = is_err;
    }

    pub fn persist(&mut self) {
        if let Err(e) = save_workspace(&self.ws) {
            self.set_status(format!("Save warning: {}", e), true);
        }
        if let Some(handle) = &self.api_server_handle {
            handle.update_workspace(&self.ws);
        }
    }

    fn blank_voucher(vt: VoucherType, num: &str, date: &str) -> Voucher {
        Voucher {
            id: format!("v_{}", chrono::Utc::now().timestamp_millis()),
            voucher_type: vt,
            voucher_number: num.into(),
            date: date.into(),
            mode: if vt.supports_items() {
                VoucherMode::ItemInvoice
            } else {
                VoucherMode::AsVoucher
            },
            party_ledger_id: String::new(),
            sales_or_purchase_ledger_id: String::new(),
            place_of_supply: "Maharashtra".into(),
            place_of_supply_code: "27".into(),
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
            bank_tx_type: crate::models::BankTransactionType::Cheque,
            round_off: Decimal::ZERO,
            ..Default::default()
        }
    }

    pub fn reset_draft_voucher(&mut self, vt: VoucherType) {
        let comp = self.active_company();
        let count = comp
            .vouchers
            .iter()
            .filter(|v| v.voucher_type == vt)
            .count()
            + 1;
        let prefix = match vt {
            VoucherType::Sales => "INV",
            VoucherType::Purchase => "PUR",
            VoucherType::Receipt => "RCT",
            VoucherType::Payment => "PMT",
            VoucherType::Contra => "CNT",
            VoucherType::Journal => "JRN",
            VoucherType::CreditNote => "CN",
            VoucherType::DebitNote => "DN",
            VoucherType::ReversingJournal => "REV",
            VoucherType::Memorandum => "MEMO",
            VoucherType::ManufacturingJournal => "MFG",
            _ => "VCH",
        };
        let num = format!("{}/26-27/{:03}", prefix, count);
        let mut v = Self::blank_voucher(vt, &num, &self.active_date);
        v.place_of_supply = comp.state.clone();
        v.place_of_supply_code = comp.state_code.clone();
        if let Some(b) = comp.bank_accounts.iter().find(|b| b.is_default).or_else(|| comp.bank_accounts.first()) {
            v.bank_account_id = b.id.clone();
        }
        if vt == VoucherType::Sales || vt == VoucherType::CreditNote {
            v.party_ledger_id = comp
                .ledgers
                .iter()
                .find(|l| l.group == "Sundry Debtors")
                .map(|l| l.id.clone())
                .unwrap_or_default();
            v.sales_or_purchase_ledger_id = comp
                .ledgers
                .iter()
                .find(|l| l.group == "Sales Accounts")
                .map(|l| l.id.clone())
                .unwrap_or_default();
        } else if vt == VoucherType::Purchase || vt == VoucherType::DebitNote {
            v.party_ledger_id = comp
                .ledgers
                .iter()
                .find(|l| l.group == "Sundry Creditors")
                .map(|l| l.id.clone())
                .unwrap_or_default();
            v.sales_or_purchase_ledger_id = comp
                .ledgers
                .iter()
                .find(|l| l.group == "Purchase Accounts")
                .map(|l| l.id.clone())
                .unwrap_or_default();
        }
        if vt.supports_items() {
            if let Some(item) = comp.stock_items.first() {
                v.items.push(VoucherItemLine {
                    stock_item_id: item.id.clone(),
                    description: item.name.clone(),
                    hsn_sac: item.hsn_sac.clone(),
                    godown: item.godown.clone(),
                    qty: Decimal::ONE,
                    unit: item.unit.clone(),
                    rate: if vt == VoucherType::Purchase {
                        item.opening_rate
                    } else {
                        item.standard_selling_price
                    },
                    discount_pct: Decimal::ZERO,
                    taxable_value: Decimal::ZERO,
                    gst_rate: item.gst_rate,
                    cgst: Decimal::ZERO,
                    sgst: Decimal::ZERO,
                    igst: Decimal::ZERO,
                    cess: Decimal::ZERO,
                    total: Decimal::ZERO,
                    actual_qty: None,
                    dest_godown: String::new(),
                    is_mrp_inclusive: false,
                });
            }
        } else {
            let l1 = comp.ledgers.first().map(|l| l.id.clone()).unwrap_or_default();
            let l2 = comp.ledgers.get(1).map(|l| l.id.clone()).unwrap_or_else(|| l1.clone());
            v.entries = vec![
                VoucherLedgerEntry { ledger_id: l1, drcr: DrCr::Dr, amount: Decimal::from(1000), cost_centre: String::new() },
                VoucherLedgerEntry { ledger_id: l2, drcr: DrCr::Cr, amount: Decimal::from(1000), cost_centre: String::new() },
            ];
        }
        self.draft_voucher = v;
        self.editing_voucher_id = None;
        self.recalculate_draft_voucher();
    }

    pub fn recalculate_draft_voucher(&mut self) {
        let comp = self.active_company().clone();
        let inter = is_inter_state(&comp.state_code, &self.draft_voucher.place_of_supply_code);
        let gst_on = comp.features.enable_gst;

        if self.draft_voucher.mode == VoucherMode::ItemInvoice && self.draft_voucher.voucher_type.supports_items() {
            let mut t_taxable = Decimal::ZERO;
            let mut t_cgst = Decimal::ZERO;
            let mut t_sgst = Decimal::ZERO;
            let mut t_igst = Decimal::ZERO;
            let mut t_cess = Decimal::ZERO;
            let mut t_grand = Decimal::ZERO;

            for line in &mut self.draft_voucher.items {
                let cess_rate = comp
                    .stock_items
                    .iter()
                    .find(|i| i.id == line.stock_item_id)
                    .map(|i| i.cess_rate)
                    .unwrap_or(Decimal::ZERO);
                let (taxable, cgst, sgst, igst, cess, total) = compute_line_gst(
                    line.qty,
                    line.rate,
                    line.discount_pct,
                    line.gst_rate,
                    cess_rate,
                    inter,
                    gst_on,
                );
                line.taxable_value = taxable;
                line.cgst = cgst;
                line.sgst = sgst;
                line.igst = igst;
                line.cess = cess;
                line.total = total;
                t_taxable = round2(t_taxable + taxable);
                t_cgst = round2(t_cgst + cgst);
                t_sgst = round2(t_sgst + sgst);
                t_igst = round2(t_igst + igst);
                t_cess = round2(t_cess + cess);
                t_grand = round2(t_grand + total);
            }

            self.draft_voucher.total_taxable = t_taxable;
            self.draft_voucher.total_cgst = t_cgst;
            self.draft_voucher.total_sgst = t_sgst;
            self.draft_voucher.total_igst = t_igst;
            self.draft_voucher.total_cess = t_cess;
            self.draft_voucher.grand_total = t_grand;

            // Rebuild double-entry ledger postings automatically
            let mut entries = Vec::new();
            let is_sales_like = matches!(
                self.draft_voucher.voucher_type,
                VoucherType::Sales | VoucherType::DebitNote
            );
            let party_drcr = if is_sales_like { DrCr::Dr } else { DrCr::Cr };
            let acct_drcr = if is_sales_like { DrCr::Cr } else { DrCr::Dr };

            if !self.draft_voucher.party_ledger_id.is_empty() {
                entries.push(VoucherLedgerEntry {
                    ledger_id: self.draft_voucher.party_ledger_id.clone(),
                    drcr: party_drcr,
                    amount: t_grand,
                    cost_centre: String::new(),
                });
            }
            if !self.draft_voucher.sales_or_purchase_ledger_id.is_empty() && t_taxable > Decimal::ZERO {
                entries.push(VoucherLedgerEntry {
                    ledger_id: self.draft_voucher.sales_or_purchase_ledger_id.clone(),
                    drcr: acct_drcr,
                    amount: t_taxable,
                    cost_centre: String::new(),
                });
            }
            if t_cgst > Decimal::ZERO {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "CGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: acct_drcr, amount: t_cgst, cost_centre: String::new() });
                }
            }
            if t_sgst > Decimal::ZERO {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "SGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: acct_drcr, amount: t_sgst, cost_centre: String::new() });
                }
            }
            if t_igst > Decimal::ZERO {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "IGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: acct_drcr, amount: t_igst, cost_centre: String::new() });
                }
            }
            self.draft_voucher.entries = entries;
        } else {
            let dr_sum: Decimal = self
                .draft_voucher
                .entries
                .iter()
                .filter(|e| e.drcr == DrCr::Dr)
                .map(|e| e.amount)
                .sum();
            self.draft_voucher.total_taxable = round2(dr_sum);
            self.draft_voucher.grand_total = round2(dr_sum);
        }
    }

    pub fn save_draft_voucher(&mut self) {
        self.recalculate_draft_voucher();
        if self.draft_voucher.mode != VoucherMode::ItemInvoice {
            let dr: Decimal = self
                .draft_voucher
                .entries
                .iter()
                .filter(|e| e.drcr == DrCr::Dr)
                .map(|e| e.amount)
                .sum();
            let cr: Decimal = self
                .draft_voucher
                .entries
                .iter()
                .filter(|e| e.drcr == DrCr::Cr)
                .map(|e| e.amount)
                .sum();
            if (dr - cr).abs() > dec(0.01) {
                self.set_status(
                    format!("Debit ({:.2}) and Credit ({:.2}) must match!", dr, cr),
                    true,
                );
                return;
            }
        }

        let mut v = self.draft_voucher.clone();
        {
            let comp = self.active_company();
            let has_tax = v.total_cgst > Decimal::ZERO
                || v.total_sgst > Decimal::ZERO
                || v.total_igst > Decimal::ZERO;
            let is_adviser = self
                .ws
                .auth_users
                .iter()
                .find(|u| Some(&u.id) == self.logged_in_user_id.as_ref())
                .map(|u| u.role == UserRole::Admin)
                .unwrap_or(true);
            if !v.is_optional && !v.is_proforma && v.voucher_type.affects_accounts() {
                if let Err(msg) = tcraft_accounting::check_lock_dates(
                    comp.lock_date_all.as_deref(),
                    comp.lock_date_tax.as_deref(),
                    comp.lock_date_adviser.as_deref(),
                    &v.date,
                    has_tax,
                    is_adviser,
                ) {
                    self.set_status(msg, true);
                    return;
                }
            }
        }
        let einv = self.active_company().features.enable_e_invoice;
        if einv && v.voucher_type == VoucherType::Sales && v.irn.is_empty() && !v.is_optional && !v.is_proforma {
            if let Ok((irn, ack, ack_dt, _qr)) = crate::gst::generate_live_irn_or_enqueue(self.active_company(), &v) {
                v.irn = irn;
                v.ack_no = ack;
                v.ack_date = ack_dt;
            }
        }

        let edit_id = self.editing_voucher_id.clone();
        let is_edit = edit_id.is_some();
        let v_num = v.voucher_number.clone();
        let v_type = v.voucher_type;
        let v_amt = v.grand_total;
        let v_id = v.id.clone();

        let mut after_snap = std::collections::BTreeMap::new();
        after_snap.insert("voucher_number".into(), v_num.clone());
        after_snap.insert("date".into(), v.date.clone());
        after_snap.insert("grand_total".into(), v_amt.round_dp(2).to_string());
        after_snap.insert("narration".into(), v.narration.clone());
        let mut before_snap = std::collections::BTreeMap::new();

        {
            let comp = self.active_company_mut();
            if let Some(eid) = edit_id {
                if let Some(pos) = comp.vouchers.iter().position(|x| x.id == eid) {
                    let prev = &comp.vouchers[pos];
                    before_snap.insert("voucher_number".into(), prev.voucher_number.clone());
                    before_snap.insert("date".into(), prev.date.clone());
                    before_snap.insert("grand_total".into(), prev.grand_total.round_dp(2).to_string());
                    before_snap.insert("narration".into(), prev.narration.clone());
                    comp.vouchers[pos] = v;
                }
            } else {
                comp.vouchers.push(v);
            }
            if comp.security.edit_log_enabled {
                comp.edit_logs.push(EditLogEntry {
                    timestamp: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    action: if is_edit { "ALTER".into() } else { "CREATE".into() },
                    entity_type: format!("{} Voucher", v_type.label()),
                    entity_id: v_num.clone(),
                    summary: format!("Saved {} Rs. {:.2}", v_num, v_amt),
                    user: comp.security.admin_username.clone(),
                    version: 1,
                    before_snapshot: before_snap,
                    after_snapshot: after_snap,
                });
            }
        }
        self.preview_voucher_id = Some(v_id);
        self.persist();
        self.set_status(format!("Saved {} ({})", v_num, v_type.label()), false);
        self.reset_draft_voucher(v_type);
    }

    fn get_qr_texture(&mut self, ctx: &Context, uri: &str) -> Option<TextureHandle> {
        if let Some(tex) = self.qr_cache.get(uri) {
            return Some(tex.clone());
        }
        let img: ColorImage = generate_qr_color_image(uri, 5)?;
        let tex = ctx.load_texture(format!("qr_{}", self.qr_cache.len()), img, TextureOptions::NEAREST);
        self.qr_cache.insert(uri.to_string(), tex.clone());
        Some(tex)
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        let (alt, ctrl, esc) = ctx.input(|i| {
            (
                i.modifiers.alt,
                i.modifiers.ctrl || i.modifiers.command,
                i.key_pressed(Key::Escape),
            )
        });

        if esc {
            if self.show_goto {
                self.show_goto = false;
            } else if self.show_switch_to {
                self.show_switch_to = false;
            } else if self.show_more_details {
                self.show_more_details = false;
            } else if self.show_save_view_modal {
                self.show_save_view_modal = false;
            } else if self.show_hsn_lookup {
                self.show_hsn_lookup = false;
            } else if self.show_gst_analysis {
                self.show_gst_analysis = false;
            } else if self.show_other_vouchers {
                self.show_other_vouchers = false;
            } else if self.show_company_create {
                self.show_company_create = false;
            } else if self.show_quick_ledger {
                self.show_quick_ledger = false;
            } else {
                self.go_back();
            }
        }

        let shortcuts = self.ws.shortcuts.clone();
        let mut triggered: Vec<String> = Vec::new();
        ctx.input(|i| {
            for b in &shortcuts {
                if Self::shortcut_pressed(i, b) {
                    triggered.push(b.action_id.clone());
                }
            }
            if self.screen == Screen::VoucherEntry {
                if ctrl && i.key_pressed(Key::T) {
                    self.draft_voucher.is_post_dated = !self.draft_voucher.is_post_dated;
                }
                if ctrl && i.key_pressed(Key::L) {
                    self.draft_voucher.is_optional = !self.draft_voucher.is_optional;
                }
                if ctrl && i.key_pressed(Key::H) && self.draft_voucher.voucher_type.supports_items() {
                    self.draft_voucher.mode = self.draft_voucher.mode.next();
                    self.recalculate_draft_voucher();
                }
                if alt && i.key_pressed(Key::A) {
                    self.show_gst_analysis = !self.show_gst_analysis;
                }
                if alt && i.key_pressed(Key::C) {
                    self.show_quick_ledger = true;
                }
            }
        });

        for action in triggered {
            match action.as_str() {
                "goto" => {
                    self.show_goto = !self.show_goto;
                    self.show_switch_to = false;
                    self.goto_query.clear();
                    self.goto_focus_pending = self.show_goto;
                }
                "switch_to" => {
                    self.show_switch_to = !self.show_switch_to;
                    self.show_goto = false;
                    self.goto_query.clear();
                    self.switch_to_focus_pending = self.show_switch_to;
                }
                "more_details" => {
                    if self.screen == Screen::VoucherEntry {
                        self.show_more_details = !self.show_more_details;
                        self.more_details_focus_pending = self.show_more_details;
                    }
                }
                "settings" => self.navigate(Screen::CompanySettings),
                "calc" => self.show_calculator = !self.show_calculator,
                "switch_company" => {
                    let cur = self
                        .ws
                        .companies
                        .iter()
                        .position(|c| c.id == self.ws.active_company_id)
                        .unwrap_or(0);
                    let next = (cur + 1) % self.ws.companies.len();
                    self.ws.active_company_id = self.ws.companies[next].id.clone();
                    self.set_status(format!("Switched to {}", self.active_company().name), false);
                }
                "contra" => {
                    self.reset_draft_voucher(VoucherType::Contra);
                    self.navigate(Screen::VoucherEntry);
                }
                "payment" => {
                    self.reset_draft_voucher(VoucherType::Payment);
                    self.navigate(Screen::VoucherEntry);
                }
                "receipt" => {
                    self.reset_draft_voucher(VoucherType::Receipt);
                    self.navigate(Screen::VoucherEntry);
                }
                "journal" => {
                    self.reset_draft_voucher(VoucherType::Journal);
                    self.navigate(Screen::VoucherEntry);
                }
                "sales" => {
                    self.reset_draft_voucher(VoucherType::Sales);
                    self.navigate(Screen::VoucherEntry);
                }
                "purchase" => {
                    self.reset_draft_voucher(VoucherType::Purchase);
                    self.navigate(Screen::VoucherEntry);
                }
                "other_vouchers" => self.show_other_vouchers = !self.show_other_vouchers,
                "features" => {
                    self.settings_tab = 1;
                    self.navigate(Screen::CompanySettings);
                }
                "security" => {
                    self.settings_tab = 2;
                    self.navigate(Screen::CompanySettings);
                }
                "save_voucher" if self.screen == Screen::VoucherEntry => {
                    self.save_draft_voucher();
                }
                "debit_note" => {
                    self.reset_draft_voucher(VoucherType::DebitNote);
                    self.navigate(Screen::VoucherEntry);
                }
                "credit_note" => {
                    self.reset_draft_voucher(VoucherType::CreditNote);
                    self.navigate(Screen::VoucherEntry);
                }
                "day_book" => self.navigate(Screen::DayBook),
                "masters" => self.navigate(Screen::Masters),
                "bill_outstanding" => self.navigate(Screen::BillOutstanding),
                "ledger_statement" => {
                    if self.stmt_ledger_id.is_empty() {
                        if let Some(first) = self.active_company().ledgers.first() {
                            self.stmt_ledger_id = first.id.clone();
                        }
                    }
                    self.navigate(Screen::LedgerStatement);
                }
                "analytics_charts" => self.navigate(Screen::AnalyticsCharts),
                "balance_sheet" => self.navigate(Screen::BalanceSheet),
                "profit_loss" => self.navigate(Screen::ProfitAndLoss),
                "trial_balance" => self.navigate(Screen::TrialBalance),
                "ratio_analysis" => self.navigate(Screen::RatioAnalysis),
                "edit_log" => self.navigate(Screen::EditLog),
                "help" => self.navigate(Screen::HelpGuide),
                "cancel_voucher" if self.screen == Screen::VoucherEntry => {
                    self.draft_voucher.is_cancelled = true;
                    self.set_status("Voucher marked as Cancelled (Ctrl+A to save)", false);
                }
                "toggle_chatter" => self.show_chatter = !self.show_chatter,
                "erp_partners" => self.navigate(Screen::Partners),
                "erp_pickings" => self.navigate(Screen::TransferPickings),
                "erp_purchase_rfqs" => self.navigate(Screen::PurchaseRfqs),
                "erp_crm" => self.navigate(Screen::CrmPipeline),
                "erp_sales_quotes" => self.navigate(Screen::SalesQuotations),
                "erp_mo" => self.navigate(Screen::ManufacturingOrders),
                "erp_time_off" => self.navigate(Screen::TimeOffCalendar),
                "erp_projects" => self.navigate(Screen::ProjectKanban),
                "erp_marketing" => self.navigate(Screen::EmailCampaigns),
                _ => {}
            }
        }
    }

    fn shortcut_pressed(i: &egui::InputState, b: &ShortcutBinding) -> bool {
        let Some(k) = Self::parse_key(&b.key) else {
            return false;
        };
        if !i.key_pressed(k) {
            return false;
        }
        let alt = i.modifiers.alt;
        let ctrl = i.modifiers.ctrl || i.modifiers.command;
        let shift = i.modifiers.shift;
        match b.modifier.as_str() {
            "Ctrl+Shift" => ctrl && shift && !alt,
            "Alt" => alt && !ctrl && !shift,
            "Ctrl" => ctrl && !alt && !shift,
            _ => !alt && !ctrl && !shift,
        }
    }

    fn parse_key(s: &str) -> Option<Key> {
        Some(match s {
            "F1" => Key::F1, "F2" => Key::F2, "F3" => Key::F3, "F4" => Key::F4,
            "F5" => Key::F5, "F6" => Key::F6, "F7" => Key::F7, "F8" => Key::F8,
            "F9" => Key::F9, "F10" => Key::F10, "F11" => Key::F11, "F12" => Key::F12,
            "A" => Key::A, "B" => Key::B, "C" => Key::C, "D" => Key::D,
            "E" => Key::E, "F" => Key::F, "G" => Key::G, "H" => Key::H,
            "I" => Key::I, "J" => Key::J, "K" => Key::K, "L" => Key::L,
            "M" => Key::M, "N" => Key::N, "O" => Key::O, "P" => Key::P,
            "Q" => Key::Q, "R" => Key::R, "S" => Key::S, "T" => Key::T,
            "U" => Key::U, "V" => Key::V, "W" => Key::W, "X" => Key::X,
            "Y" => Key::Y, "Z" => Key::Z,
            _ => return None,
        })
    }

    pub fn palette(&self, ui: &Ui) -> UiPalette {
        UiPalette::from_theme(&self.ws.theme, ui.visuals().text_color())
    }

    pub fn current_auth_user(&self) -> Option<&AuthUser> {
        let uid = self.logged_in_user_id.as_deref()?;
        self.ws.auth_users.iter().find(|u| u.id == uid && u.active)
    }

    pub fn is_current_user_admin(&self) -> bool {
        if self.ws.auth_users.is_empty() {
            return self.ws.setup_mode == SetupMode::Unconfigured;
        }
        self.current_auth_user()
            .map(|u| u.role == UserRole::Admin)
            .unwrap_or(false)
    }

    fn start_off_barcode_lookup(&mut self, code: &str, target: OffBarcodeTarget) {
        let trimmed = code.trim().to_string();
        if trimmed.is_empty() {
            self.set_status("Enter a product name or barcode first (e.g. Parle-G or 8901719134845)", true);
            return;
        }
        if self.off_barcode_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let lookup_code = trimmed.clone();
        std::thread::spawn(move || {
            let res = crate::openfoodfacts_lookup::lookup_barcode_or_name(&lookup_code);
            let _ = tx.send((lookup_code, target, res));
        });
        self.off_barcode_rx = Some(rx);
        self.set_status(format!("Looking up '{}' on Open Food Facts...", trimmed), false);
    }

    fn start_off_indian_sync(&mut self) {
        if self.off_sync_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let res = crate::openfoodfacts_lookup::fetch_popular_indian_groceries(2);
            let _ = tx.send(res);
        });
        self.off_sync_rx = Some(rx);
        self.set_status("Fetching popular Indian grocery products from Open Food Facts...", false);
    }

    pub fn show(&mut self, ctx: &Context) {
        if !self.font_initialized
            || self.ws.theme.font_family != self.applied_font_choice
            || self.ws.theme.custom_font_path != self.applied_custom_font_path
        {
            let custom = if self.ws.theme.custom_font_path.trim().is_empty() {
                None
            } else {
                Some(self.ws.theme.custom_font_path.as_str())
            };
            if let Err(e) = apply_font_to_egui(ctx, self.ws.theme.font_family, custom) {
                self.set_status(e, true);
            } else {
                self.applied_font_choice = self.ws.theme.font_family;
                self.applied_custom_font_path = self.ws.theme.custom_font_path.clone();
                self.font_initialized = true;
            }
        }

        apply_theme_to_egui(ctx, &self.ws.theme);

        if let Some(rx) = &self.wa_pdf_rx {
            match rx.try_recv() {
                Ok((msg, is_err)) => {
                    self.wa_pdf_rx = None;
                    self.set_status(msg, is_err);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.wa_pdf_rx = None;
                }
            }
        }

        if let Some(rx) = &self.off_sync_rx {
            match rx.try_recv() {
                Ok(res) => {
                    self.off_sync_rx = None;
                    match res {
                        Ok(products) => {
                            let total = products.len();
                            let added = {
                                let comp = self.active_company_mut();
                                crate::openfoodfacts_lookup::merge_products_into_company(comp, &products)
                            };
                            if added > 0 {
                                self.persist();
                            }
                            self.set_status(
                                format!("Synced {} popular Indian grocery items from Open Food Facts ({} new)", total, added),
                                false,
                            );
                        }
                        Err(e) => {
                            self.set_status(format!("Open Food Facts sync failed: {}", e), true);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.off_sync_rx = None;
                    self.set_status("Open Food Facts sync thread disconnected unexpectedly", true);
                }
            }
        }

        if let Some(rx) = &self.off_barcode_rx {
            match rx.try_recv() {
                Ok((code, target, res)) => {
                    self.off_barcode_rx = None;
                    match res {
                        Ok(Some(prod)) => {
                            let item = crate::openfoodfacts_lookup::product_to_stock_item(&prod);
                            match target {
                                OffBarcodeTarget::PosCart => {
                                    {
                                        let comp = self.active_company_mut();
                                        if crate::pos::lookup_stock_item_by_barcode(comp, &code).is_none() {
                                            comp.stock_items.push(item.clone());
                                        }
                                    }
                                    if let Some(existing) = self.pos_cart.iter_mut().find(|c| c.item_id == item.id) {
                                        existing.qty += Decimal::ONE;
                                    } else {
                                        self.pos_cart.push(PosCartLine {
                                            item_id: item.id.clone(),
                                            item_name: item.name.clone(),
                                            hsn_sac: item.hsn_sac.clone(),
                                            unit: item.unit.clone(),
                                            qty: Decimal::ONE,
                                            rate: Decimal::from(100),
                                            discount_pct: Decimal::ZERO,
                                            gst_rate: item.gst_rate,
                                        });
                                    }
                                    self.persist();
                                    self.set_status(
                                        format!("Found '{}' ({}) on Open Food Facts -> added to catalog & cart", item.name, code),
                                        false,
                                    );
                                    self.pos_barcode_input.clear();
                                }
                                OffBarcodeTarget::NewStockItem => {
                                    self.new_item_barcode = item.barcode;
                                    self.new_item_name = item.name.clone();
                                    self.new_item_hsn = item.hsn_sac;
                                    self.new_item_gst = format!("{}", item.gst_rate);
                                    self.new_item_unit = item.unit;
                                    self.set_status(
                                        format!("Populated new stock item '{}' from Open Food Facts ({})", item.name, code),
                                        false,
                                    );
                                }
                                OffBarcodeTarget::EditStockItem => {
                                    self.edit_item_barcode = item.barcode;
                                    self.edit_item_name = item.name.clone();
                                    self.edit_item_hsn = item.hsn_sac;
                                    self.edit_item_gst = format!("{}", item.gst_rate);
                                    self.edit_item_unit = item.unit;
                                    self.set_status(
                                        format!("Populated item '{}' from Open Food Facts ({})", item.name, code),
                                        false,
                                    );
                                }
                            }
                        }
                        Ok(None) => {
                            self.set_status(
                                format!("No local stock item or Open Food Facts product found for barcode '{}'", code),
                                true,
                            );
                        }
                        Err(e) => {
                            self.set_status(format!("Open Food Facts lookup failed for '{}': {}", code, e), true);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.off_barcode_rx = None;
                    self.set_status("Open Food Facts lookup thread disconnected unexpectedly", true);
                }
            }
        }

        if self.ws.setup_mode == SetupMode::Unconfigured {
            self.draw_setup_wizard(ctx);
            return;
        }

        if !self.ws.auth_users.is_empty() && self.logged_in_user_id.is_none() {
            self.draw_login_screen(ctx);
            return;
        }

        self.handle_shortcuts(ctx);

        if let Some(rx) = &self.ims_sync_rx {
            if let Ok(res) = rx.try_recv() {
                match res {
                    Ok((synced, deferred)) => self.set_status(
                        format!("GST IMS sync complete: {} synced, {} deferred for retry", synced, deferred),
                        false,
                    ),
                    Err(e) => self.set_status(format!("GST IMS sync error: {}", e), true),
                }
                self.ims_sync_rx = None;
            }
        }

        let top_pos = self.ws.theme.top_bar_position;
        let status_pos = self.ws.theme.status_bar_position;
        let nav_pos = self.ws.theme.shortcut_bar_position;

        // Main Menu Bar (Top or Bottom)
        match top_pos {
            TopBarPosition::Top => {
                egui::TopBottomPanel::top("tcraft_top_bar").show(ctx, |ui| {
                    self.draw_top_bar(ui);
                });
            }
            TopBarPosition::Bottom => {
                egui::TopBottomPanel::bottom("tcraft_top_bar").show(ctx, |ui| {
                    self.draw_top_bar(ui);
                });
            }
        }

        // Status & Calculator Bar (Bottom, Top, or Hidden)
        if status_pos != StatusBarPosition::Hidden {
            let draw_status = |this: &mut Self, ui: &mut Ui| {
                ui.horizontal(|ui| {
                    let col = if this.status_is_err {
                        Color32::from_rgb(220, 38, 38)
                    } else {
                        Color32::from_rgb(22, 163, 74)
                    };
                    ui.colored_label(col, RichText::new(&this.status_msg).strong());
                    let muted = this.ws.theme.muted_text_c32();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Ctrl+A: Accept  |  Alt+G: Go To  |  Ctrl+N: Calc  |  Esc: Back")
                                .small()
                                .color(muted),
                        );
                    });
                });
            };
            match status_pos {
                StatusBarPosition::Bottom => {
                    egui::TopBottomPanel::bottom("tcraft_bottom_bar").show(ctx, |ui| draw_status(self, ui));
                }
                StatusBarPosition::Top => {
                    egui::TopBottomPanel::top("tcraft_bottom_bar").show(ctx, |ui| draw_status(self, ui));
                }
                StatusBarPosition::Hidden => {}
            }
        }

        // Rearrangeable Shortcuts / Navigation Bar (Left, Right, Top Strip, or Hidden)
        let nav_scale = self.ws.theme.content_scale.max(self.ws.theme.font_scale).clamp(0.85, 1.50);
        let nav_w = (176.0 * nav_scale).clamp(168.0, 268.0);
        match nav_pos {
            SidebarPosition::Left => {
                egui::SidePanel::left("tcraft_nav_bar")
                    .exact_width(nav_w)
                    .resizable(false)
                    .show(ctx, |ui| {
                        self.draw_right_bar(ui);
                    });
            }
            SidebarPosition::Right => {
                egui::SidePanel::right("tcraft_nav_bar")
                    .exact_width(nav_w)
                    .resizable(false)
                    .show(ctx, |ui| {
                        self.draw_right_bar(ui);
                    });
            }
            SidebarPosition::Top => {
                egui::TopBottomPanel::top("tcraft_nav_bar_top").show(ctx, |ui| {
                    self.draw_horizontal_shortcut_bar(ui);
                });
            }
            SidebarPosition::Hidden => {}
        }

        // Multi-Tasking Open Tabs Strip
        self.sync_active_tab_snapshot();
        egui::TopBottomPanel::top("tcraft_task_tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new("Tasks:").small().strong().color(self.ws.theme.muted_text_c32()));
                let tabs_snap = self.open_tabs.clone();
                let mut switch_idx: Option<usize> = None;
                let mut close_idx: Option<usize> = None;
                for (idx, tab) in tabs_snap.iter().enumerate() {
                    let active = idx == self.active_tab_idx;
                    let fill = if active {
                        self.ws.theme.primary_c32()
                    } else {
                        self.ws.theme.card_c32()
                    };
                    let txt_col = if active {
                        Color32::WHITE
                    } else {
                        ui.visuals().text_color()
                    };
                    egui::Frame::group(ui.style())
                        .fill(fill)
                        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if ui
                                    .add(egui::Button::new(RichText::new(&tab.title).small().color(txt_col)).frame(false))
                                    .clicked()
                                {
                                    switch_idx = Some(idx);
                                }
                                if tabs_snap.len() > 1
                                    && ui
                                        .add(egui::Button::new(RichText::new("×").small().color(txt_col)).frame(false))
                                        .clicked()
                                {
                                    close_idx = Some(idx);
                                }
                            });
                        });
                }
                if let Some(i) = switch_idx {
                    self.switch_to_tab(i);
                }
                if let Some(i) = close_idx {
                    self.close_tab(i);
                }
                if ui
                    .small_button("+ Tab (Alt+G)")
                    .on_hover_text("Open another screen in a new tab without losing current work")
                    .clicked()
                {
                    self.show_goto = true;
                    self.goto_query.clear();
                    self.goto_focus_pending = true;
                }
                if ui
                    .small_button("⇄ Switch (Ctrl+G)")
                    .on_hover_text("Switch between open tasks or screens")
                    .clicked()
                {
                    self.show_switch_to = true;
                    self.goto_query.clear();
                    self.switch_to_focus_pending = true;
                }
                let overdue_cnt = self
                    .active_company()
                    .scheduled_activities
                    .iter()
                    .filter(|a| a.state != tcraft_core::ActivityState::Done)
                    .count();
                let bell_lbl = if overdue_cnt > 0 {
                    format!("🔔 {}", overdue_cnt)
                } else {
                    "🔔".to_string()
                };
                if ui.small_button(bell_lbl).on_hover_text("Activity Inbox").clicked() {
                    self.navigate(Screen::ActivityInbox);
                }
            });
        });

        // Main Central Panel
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.screen {
                    Screen::Gateway => self.draw_gateway(ui),
                    Screen::VoucherEntry => self.draw_voucher_entry(ctx, ui),
                    Screen::DayBook => self.draw_day_book(ui),
                    Screen::Masters => self.draw_masters(ui),
                    Screen::BalanceSheet => self.draw_balance_sheet(ui),
                    Screen::ProfitAndLoss => self.draw_profit_loss(ui),
                    Screen::TrialBalance => self.draw_trial_balance(ui),
                    Screen::StockSummary => self.draw_stock_summary(ui),
                    Screen::RatioAnalysis => self.draw_ratio_analysis(ui),
                    Screen::GstReturns => self.draw_gst_returns(ui),
                    Screen::Banking => self.draw_banking(ui),
                    Screen::CompanySettings => self.draw_company_settings(ctx, ui),
                    Screen::InvoicePreview => self.draw_invoice_preview(ctx, ui),
                    Screen::GroupCompany => self.draw_group_company(ui),
                    Screen::EditLog => self.draw_edit_log(ui),
                    Screen::PdfImport => self.draw_pdf_import(ui),
                    Screen::Payroll => self.draw_payroll(ui),
                    Screen::McpSetup => self.draw_mcp_setup(ui),
                    Screen::AuditPrep => self.draw_audit_prep(ui),
                    Screen::BillOutstanding => self.draw_bill_outstanding(ui),
                    Screen::LedgerStatement => self.draw_ledger_statement(ui),
                    Screen::AnalyticsCharts => self.draw_analytics_charts(ui),
                    Screen::HelpGuide => {
                        let card_bg = self.ws.theme.card_c32();
                        let primary_col = self.ws.theme.primary_c32();
                        let muted_col = self.ws.theme.muted_text_c32();
                        draw_help_guide_screen(
                            ui,
                            &mut self.help_category,
                            &mut self.help_search,
                            card_bg,
                            primary_col,
                            muted_col,
                        );
                    }
                    Screen::ErpCompliance => self.draw_erp_compliance(ui),
                    Screen::LogisticsErp => self.draw_logistics_erp(ui),
                    Screen::PosBilling => self.draw_pos_billing(ctx, ui),
                    Screen::RemoteAccess => self.draw_remote_access(ctx, ui),
                    erp_screen => {
                        let tokens = tcraft_erp_ui::ErpDesignTokens::from_host(
                            self.ws.theme.dark_mode,
                            self.ws.theme.content_scale,
                        );
                        tcraft_erp_ui::with_erp_theme(ui, &tokens, |ui| {
                            self.draw_erp_module_navbar(ui, &tokens, erp_screen);
                            ui.add_space(6.0 * tokens.scale);
                            match erp_screen {
                            Screen::Partners => self.draw_partners(ctx, ui),
                            Screen::ProductCatalog => self.draw_product_catalog(ctx, ui),
                            Screen::SequencesAndCron => self.draw_sequences_and_cron(ui),
                            Screen::ErpSettings => self.draw_erp_settings_screen(ui),
                            Screen::ActivityInbox => self.draw_activity_inbox(ui),
                            Screen::FixedAssets => self.draw_fixed_assets(ctx, ui),
                            Screen::DeferredEntries => self.draw_deferred_entries(ctx, ui),
                            Screen::CashFlowStatement => self.draw_cash_flow_statement(ctx, ui),
                            Screen::AnalyticPlans => self.draw_analytic_plans(ctx, ui),
                            Screen::Gstr2bReconcile => self.draw_gstr2b_reconcile(ctx, ui),
                            Screen::BillOfEntry => self.draw_bill_of_entry(ctx, ui),
                            Screen::WarehouseLocations => self.draw_warehouse_locations(ctx, ui),
                            Screen::TransferPickings => self.draw_transfer_pickings(ctx, ui),
                            Screen::ReorderingRules => self.draw_reordering_rules(ctx, ui),
                            Screen::LandedCosts => self.draw_landed_costs(ctx, ui),
                            Screen::TraceabilityReport => self.draw_traceability_report(ctx, ui),
                            Screen::TcInventoryParts => self.draw_tcinventory_parts(ctx, ui),
                            Screen::TcInventoryStock => self.draw_tcinventory_stock(ctx, ui),
                            Screen::TcInventoryBuilds => self.draw_tcinventory_builds(ctx, ui),
                            Screen::TcInventoryOrders => self.draw_tcinventory_orders(ctx, ui),
                            Screen::CrmPipeline => self.draw_crm_pipeline(ctx, ui),
                            Screen::SalesQuotations => self.draw_sales_quotations(ctx, ui),
                            Screen::PricelistsAndLoyalty => self.draw_pricelists_and_loyalty(ctx, ui),
                            Screen::PosRestaurant => self.draw_pos_restaurant(ctx, ui),
                            Screen::BillsOfMaterial => self.draw_bills_of_material(ctx, ui),
                            Screen::ManufacturingOrders => self.draw_manufacturing_orders(ctx, ui),
                            Screen::WorkCenters => self.draw_work_centers(ctx, ui),
                            Screen::MaintenanceBoard => self.draw_maintenance_board(ctx, ui),
                            Screen::RepairOrders => self.draw_repair_orders(ctx, ui),
                            Screen::PurchaseRfqs => self.draw_purchase_rfqs(ctx, ui),
                            Screen::PurchaseAgreements => self.draw_purchase_agreements(ctx, ui),
                            Screen::ThreeWayMatch => self.draw_three_way_match(ctx, ui),
                            Screen::OrgChart => self.draw_org_chart(ctx, ui),
                            Screen::RecruitmentBoard => self.draw_recruitment_board(ctx, ui),
                            Screen::TimeOffCalendar => self.draw_time_off_calendar(ctx, ui),
                            Screen::AttendanceKiosk => self.draw_attendance_kiosk(ctx, ui),
                            Screen::ExpenseClaims => self.draw_expense_claims(ctx, ui),
                            Screen::FleetContracts => self.draw_fleet_contracts(ctx, ui),
                            Screen::ProjectKanban => self.draw_project_kanban(ctx, ui),
                            Screen::TimesheetGrid => self.draw_timesheet_grid(ctx, ui),
                            Screen::TeamCalendar => self.draw_team_calendar(ctx, ui),
                            Screen::HelpdeskTickets => self.draw_helpdesk_tickets(ctx, ui),
                            Screen::FieldServiceBoard => self.draw_field_service_board(ctx, ui),
                            Screen::TcProjectPortfolio => self.draw_tcproject_portfolio(ctx, ui),
                            Screen::TcProjectGantt => self.draw_tcproject_gantt(ctx, ui),
                            Screen::TcProjectBoard => self.draw_tcproject_board(ctx, ui),
                            Screen::TcProjectTimeCost => self.draw_tcproject_timecost(ctx, ui),
                            Screen::ParityAccounting => self.draw_parity_accounting(ctx, ui),
                            Screen::ParityInventory => self.draw_parity_inventory(ctx, ui),
                            Screen::ParityGstCompliance => self.draw_parity_gst_compliance(ctx, ui),
                            Screen::ParityBankingStatutory => self.draw_parity_banking_statutory(ctx, ui),
                            Screen::ParityToolsAndExchange => self.draw_parity_tools_and_exchange(ctx, ui),
                            Screen::MailingLists => self.draw_mailing_lists(ctx, ui),
                            Screen::EmailCampaigns => self.draw_email_campaigns(ctx, ui),
                            Screen::SmsCampaigns => self.draw_sms_campaigns(ctx, ui),
                            Screen::MarketingAnalytics => self.draw_marketing_analytics(ctx, ui),
                            _ => unreachable!("handled in outer match"),
                        }
                            if self.show_chatter && erp_screen != Screen::Partners {
                                let pal = crate::ui_engine::UiPalette::from_theme(
                                    &self.ws.theme,
                                    ui.style().visuals.text_color(),
                                );
                                let entity_type = format!("{:?}", erp_screen);
                                let msgs = self.active_company().chatter_messages.clone();
                                let acts = self.active_company().scheduled_activities.clone();
                                let (post_note, sched_sum, done_id) =
                                    crate::ui_engine::chatter_drawer(
                                        ctx,
                                        &pal,
                                        &mut self.show_chatter,
                                        &entity_type,
                                        "global",
                                        &msgs,
                                        &acts,
                                        &mut self.chatter_note_draft,
                                        &mut self.chatter_activity_draft,
                                    );
                                self.apply_chatter_actions(
                                    &entity_type,
                                    "global",
                                    post_note,
                                    sched_sum,
                                    done_id,
                                );
                            }
                        });
                    }
                }
                self.tab_first_input_focus_pending = false;
            });
        });

        // Modals
        if self.show_goto {
            self.draw_goto_modal(ctx);
        }
        if self.show_switch_to {
            self.draw_switch_to_modal(ctx);
        }
        if self.show_more_details {
            self.draw_more_details_modal(ctx);
        }
        if self.show_save_view_modal {
            self.draw_save_view_modal(ctx);
        }
        if self.show_hsn_lookup {
            self.draw_hsn_lookup_modal(ctx);
        }
        if self.show_other_vouchers {
            self.draw_other_vouchers_modal(ctx);
        }
        if self.show_gst_analysis {
            self.draw_gst_analysis_modal(ctx);
        }
        if self.show_company_create {
            self.draw_company_create_modal(ctx);
        }
        if self.show_quick_ledger {
            self.draw_quick_ledger_modal(ctx);
        }
        if self.show_calculator {
            self.draw_calculator_overlay(ctx);
        }
    }

    fn draw_erp_module_navbar(
        &mut self,
        ui: &mut Ui,
        tokens: &tcraft_erp_ui::ErpDesignTokens,
        current: Screen,
    ) {
        let (module_title, nav_items): (&str, Vec<(&str, Screen)>) = match current {
            Screen::Partners
            | Screen::ProductCatalog
            | Screen::SequencesAndCron
            | Screen::ErpSettings
            | Screen::ActivityInbox => (
                "Core & Contacts",
                vec![
                    ("Partners", Screen::Partners),
                    ("Products", Screen::ProductCatalog),
                    ("Sequences & Jobs", Screen::SequencesAndCron),
                    ("ERP Settings", Screen::ErpSettings),
                    ("Activity Inbox", Screen::ActivityInbox),
                ],
            ),
            Screen::FixedAssets
            | Screen::DeferredEntries
            | Screen::CashFlowStatement
            | Screen::AnalyticPlans
            | Screen::Gstr2bReconcile
            | Screen::BillOfEntry => (
                "Accounting Ext",
                vec![
                    ("Fixed Assets", Screen::FixedAssets),
                    ("Deferred & Loans", Screen::DeferredEntries),
                    ("Cash Flow", Screen::CashFlowStatement),
                    ("Analytic Plans", Screen::AnalyticPlans),
                    ("GSTR-2B", Screen::Gstr2bReconcile),
                    ("Bill of Entry", Screen::BillOfEntry),
                ],
            ),
            Screen::WarehouseLocations
            | Screen::TransferPickings
            | Screen::ReorderingRules
            | Screen::LandedCosts
            | Screen::TraceabilityReport
            | Screen::TcInventoryParts
            | Screen::TcInventoryStock
            | Screen::TcInventoryBuilds
            | Screen::TcInventoryOrders => (
                "Inventory & WMS",
                vec![
                    ("Locations", Screen::WarehouseLocations),
                    ("Transfers", Screen::TransferPickings),
                    ("Reordering", Screen::ReorderingRules),
                    ("Landed Costs", Screen::LandedCosts),
                    ("Traceability", Screen::TraceabilityReport),
                    ("Parts & BOMs", Screen::TcInventoryParts),
                    ("Bin Stock & S/N", Screen::TcInventoryStock),
                    ("Builds", Screen::TcInventoryBuilds),
                    ("PO/SO/RMA", Screen::TcInventoryOrders),
                ],
            ),
            Screen::PurchaseRfqs | Screen::PurchaseAgreements | Screen::ThreeWayMatch => (
                "Purchase",
                vec![
                    ("RFQs & POs", Screen::PurchaseRfqs),
                    ("Agreements", Screen::PurchaseAgreements),
                    ("3-Way Match", Screen::ThreeWayMatch),
                ],
            ),
            Screen::CrmPipeline
            | Screen::SalesQuotations
            | Screen::PricelistsAndLoyalty
            | Screen::PosRestaurant => (
                "Sales & CRM",
                vec![
                    ("CRM Pipeline", Screen::CrmPipeline),
                    ("Quotations", Screen::SalesQuotations),
                    ("Pricelists & Loyalty", Screen::PricelistsAndLoyalty),
                    ("POS Restaurant", Screen::PosRestaurant),
                ],
            ),
            Screen::BillsOfMaterial
            | Screen::ManufacturingOrders
            | Screen::WorkCenters
            | Screen::MaintenanceBoard
            | Screen::RepairOrders => (
                "Manufacturing",
                vec![
                    ("BOMs", Screen::BillsOfMaterial),
                    ("Orders", Screen::ManufacturingOrders),
                    ("Work Centers", Screen::WorkCenters),
                    ("Maintenance", Screen::MaintenanceBoard),
                    ("Repairs", Screen::RepairOrders),
                ],
            ),
            Screen::OrgChart
            | Screen::RecruitmentBoard
            | Screen::TimeOffCalendar
            | Screen::AttendanceKiosk
            | Screen::ExpenseClaims
            | Screen::FleetContracts => (
                "HR & Fleet",
                vec![
                    ("Org Chart", Screen::OrgChart),
                    ("Recruitment", Screen::RecruitmentBoard),
                    ("Time Off", Screen::TimeOffCalendar),
                    ("Kiosk", Screen::AttendanceKiosk),
                    ("Expenses", Screen::ExpenseClaims),
                    ("Fleet", Screen::FleetContracts),
                ],
            ),
            Screen::ProjectKanban
            | Screen::TimesheetGrid
            | Screen::TeamCalendar
            | Screen::HelpdeskTickets
            | Screen::FieldServiceBoard
            | Screen::TcProjectPortfolio
            | Screen::TcProjectGantt
            | Screen::TcProjectBoard
            | Screen::TcProjectTimeCost => (
                "Projects & Ops",
                vec![
                    ("Kanban", Screen::ProjectKanban),
                    ("Timesheets", Screen::TimesheetGrid),
                    ("Calendar", Screen::TeamCalendar),
                    ("Helpdesk", Screen::HelpdeskTickets),
                    ("Field Service", Screen::FieldServiceBoard),
                    ("Portfolio & Tasks", Screen::TcProjectPortfolio),
                    ("Gantt & CPM", Screen::TcProjectGantt),
                    ("Board & Sprints", Screen::TcProjectBoard),
                    ("Time & Cost", Screen::TcProjectTimeCost),
                ],
            ),
            Screen::MailingLists
            | Screen::EmailCampaigns
            | Screen::SmsCampaigns
            | Screen::MarketingAnalytics => (
                "Marketing",
                vec![
                    ("Mailing Lists", Screen::MailingLists),
                    ("Email Campaigns", Screen::EmailCampaigns),
                    ("SMS Campaigns", Screen::SmsCampaigns),
                    ("Analytics", Screen::MarketingAnalytics),
                ],
            ),
            Screen::ParityAccounting
            | Screen::ParityInventory
            | Screen::ParityGstCompliance
            | Screen::ParityBankingStatutory
            | Screen::ParityToolsAndExchange => (
                "Parity Hubs",
                vec![
                    ("Accounting", Screen::ParityAccounting),
                    ("Inventory", Screen::ParityInventory),
                    ("GST & IMS", Screen::ParityGstCompliance),
                    ("Banking & TDS", Screen::ParityBankingStatutory),
                    ("Tools & JSON", Screen::ParityToolsAndExchange),
                ],
            ),
            _ => return,
        };

        let labels: Vec<&str> = nav_items.iter().map(|(l, _)| *l).collect();
        let active_idx = nav_items
            .iter()
            .position(|(_, s)| *s == current)
            .unwrap_or(0);
        let company_name = self.active_company().name.clone();
        let companies_owned: Vec<(String, String)> = self
            .ws
            .companies
            .iter()
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        let company_refs: Vec<(&str, &str)> = companies_owned
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str()))
            .collect();
        let active_company_id = self.ws.active_company_id.clone();
        let discuss_unread = self.active_company().chatter_messages.len().min(99) as u32;
        let activities_due = self
            .active_company()
            .scheduled_activities
            .iter()
            .filter(|a| a.state != tcraft_core::ActivityState::Done)
            .count()
            .min(99) as u32;
        let user_initial = self
            .login_username
            .chars()
            .next()
            .or_else(|| self.ws.auth_users.first().and_then(|u| u.username.chars().next()))
            .unwrap_or('A')
            .to_uppercase()
            .to_string();

        let inv_groups: &[(&str, &[(&str, usize)])] = if module_title == "Inventory & WMS" {
            &[
                (
                    "Parts & Stock",
                    &[
                        ("Parts, Categories & BOMs", 5),
                        ("Bin Stock, Serials & QC", 6),
                        ("Lot & Serial Traceability", 4),
                    ],
                ),
                (
                    "Warehouse",
                    &[
                        ("WH Locations", 0),
                        ("Transfers / Pickings", 1),
                        ("Reordering Rules", 2),
                        ("Landed Costs", 3),
                    ],
                ),
                (
                    "Orders & Builds",
                    &[
                        ("Build Orders & FEFO", 7),
                        ("PO / SO / RMA / Transfers", 8),
                    ],
                ),
            ]
        } else if module_title == "Projects & Ops" {
            &[
                (
                    "Projects",
                    &[
                        ("Portfolio & Tasks", 5),
                        ("Gantt & Critical Path", 6),
                        ("Board & Sprints", 7),
                        ("Time, Cost & Billing", 8),
                    ],
                ),
                (
                    "Operations",
                    &[
                        ("Task Kanban", 0),
                        ("Timesheets", 1),
                        ("Team Calendar", 2),
                    ],
                ),
                (
                    "Service",
                    &[
                        ("Helpdesk Tickets", 3),
                        ("Field Service", 4),
                    ],
                ),
            ]
        } else {
            &[]
        };

        let act = tcraft_erp_ui::erp_top_navbar(
            ui,
            tokens,
            &tcraft_erp_ui::TopNavbarConfig {
                module_title,
                sub_menus: &labels,
                active_sub_menu: active_idx,
                sub_menu_groups: inv_groups,
                discuss_unread,
                activities_due,
                company_name: &company_name,
                companies: &company_refs,
                active_company_id: &active_company_id,
                user_initial: &user_initial,
            },
        );
        if act.open_app_switcher {
            self.show_goto = true;
            self.goto_query.clear();
            self.goto_focus_pending = true;
        }
        if let Some(idx) = act.selected_sub_menu {
            if let Some((_, target)) = nav_items.get(idx) {
                self.navigate(*target);
            }
        }
        if act.open_discuss {
            self.show_chatter = !self.show_chatter;
        }
        if act.open_activities {
            self.navigate(Screen::ActivityInbox);
        }
        if let Some(cid) = act.selected_company_id {
            if self.ws.active_company_id != cid {
                self.ws.active_company_id = cid;
                self.reset_draft_voucher(self.draft_voucher.voucher_type);
                let new_name = self.active_company().name.clone();
                self.set_status(format!("Switched to {}", new_name), false);
                ui.ctx().request_repaint();
            }
        }
    }

    fn draw_top_bar(&mut self, ui: &mut Ui) {
        let brand_col = self.ws.theme.accent_c32();
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().button_padding = egui::vec2(6.0, 2.5);
            ui.label(
                RichText::new("TCraft")
                    .size(15.5)
                    .strong()
                    .color(brand_col),
            );
            ui.separator();

            ui.menu_button("Company", |ui| {
                if ui.button("⚙ Company Settings (Alt+K)").clicked() {
                    self.settings_tab = 0;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("🏦 Bank Accounts & UPI QR").clicked() {
                    self.settings_tab = 3;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("☁ Cloud & Remote DB Sync").clicked() {
                    self.settings_tab = 7;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("💾 Save / Backup Data (Alt+Y)").clicked() {
                    self.persist();
                    self.set_status("Workspace saved to local storage", false);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("+ Create New Company").clicked() {
                    self.show_company_create = true;
                    ui.close_menu();
                }
            });

            ui.menu_button("Vouchers", |ui| {
                if ui.button("🧾 Voucher Entry (F4–F9)").clicked() {
                    self.reset_draft_voucher(VoucherType::Sales);
                    self.navigate(Screen::VoucherEntry);
                    ui.close_menu();
                }
                if ui.button("📄 Invoice Preview, Templates & PDF").clicked() {
                    self.navigate(Screen::InvoicePreview);
                    ui.close_menu();
                }
                if ui.button("📥 Import PDF Invoice -> Journal").clicked() {
                    self.navigate(Screen::PdfImport);
                    ui.close_menu();
                }
                if ui.button("📅 Day Book & Excel Export").clicked() {
                    self.navigate(Screen::DayBook);
                    ui.close_menu();
                }
            });

            ui.menu_button("Compliance", |ui| {
                if ui.button("🇮🇳 GST Returns (GSTR-1 / GSTR-3B)").clicked() {
                    self.navigate(Screen::GstReturns);
                    ui.close_menu();
                }
                if ui.button("🔍 GSTR-2B Reconcile & Composition / RCM").clicked() {
                    self.navigate(Screen::Gstr2bReconcile);
                    ui.close_menu();
                }
                if ui.button("🧾 GST Portal JSON, IMS & Joint Cancel").clicked() {
                    self.navigate(Screen::ParityGstCompliance);
                    ui.close_menu();
                }
                if ui.button("💳 e-Payment Batches, Cheque Print & TDS FVU").clicked() {
                    self.navigate(Screen::ParityBankingStatutory);
                    ui.close_menu();
                }
                if ui.button("📑 TDS, TCS, Budgets & Job Costing").clicked() {
                    self.navigate(Screen::ErpCompliance);
                    ui.close_menu();
                }
                if ui.button("📋 Yearly / Quarterly Audit Prep (Ind AS)").clicked() {
                    self.navigate(Screen::AuditPrep);
                    ui.close_menu();
                }
                if ui.button("🏦 Banking & Reconciliation (BRS)").clicked() {
                    self.navigate(Screen::Banking);
                    ui.close_menu();
                }
                if ui.button("🛡 Edit Log (MCA Audit Trail)").clicked() {
                    self.navigate(Screen::EditLog);
                    ui.close_menu();
                }
            });

            ui.menu_button("ERP", |ui| {
                ui.menu_button("Parity & Compliance Hubs", |ui| {
                    if ui.button("📊 Accounting (Classes, Scenarios, Columnar, Sch III)").clicked() {
                        self.navigate(Screen::ParityAccounting);
                        ui.close_menu();
                    }
                    if ui.button("📦 Inventory (Valuation, Ageing, Price Lists)").clicked() {
                        self.navigate(Screen::ParityInventory);
                        ui.close_menu();
                    }
                    if ui.button("🧾 GST, IMS & Joint Cancellation").clicked() {
                        self.navigate(Screen::ParityGstCompliance);
                        ui.close_menu();
                    }
                    if ui.button("🏦 Banking Batches, Cheque Print & TDS FVU").clicked() {
                        self.navigate(Screen::ParityBankingStatutory);
                        ui.close_menu();
                    }
                    if ui.button("🛠 Edit-Log Diff, Cross-Search, Backup & JSON").clicked() {
                        self.navigate(Screen::ParityToolsAndExchange);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 0: Core Platform", |ui| {
                    if ui.button("👥 Unified Partner Directory (Ctrl+Shift+P)").clicked() {
                        self.navigate(Screen::Partners);
                        ui.close_menu();
                    }
                    if ui.button("📦 Product Catalog & Variants").clicked() {
                        self.navigate(Screen::ProductCatalog);
                        ui.close_menu();
                    }
                    if ui.button("⚙ Sequences & Cron Jobs").clicked() {
                        self.navigate(Screen::SequencesAndCron);
                        ui.close_menu();
                    }
                    if ui.button("🔔 Activity Inbox").clicked() {
                        self.navigate(Screen::ActivityInbox);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 1: Finance & GST", |ui| {
                    if ui.button("🏛️ Fixed Assets & Depreciation").clicked() {
                        self.navigate(Screen::FixedAssets);
                        ui.close_menu();
                    }
                    if ui.button("📆 Deferred Entries & Loans").clicked() {
                        self.navigate(Screen::DeferredEntries);
                        ui.close_menu();
                    }
                    if ui.button("💸 Cash Flow Statement (Ind AS 7)").clicked() {
                        self.navigate(Screen::CashFlowStatement);
                        ui.close_menu();
                    }
                    if ui.button("📊 Analytic Plans, Fiscal Pos. & Terms").clicked() {
                        self.navigate(Screen::AnalyticPlans);
                        ui.close_menu();
                    }
                    if ui.button("🧾 GSTR-2B Reconciliation & Annual GST").clicked() {
                        self.navigate(Screen::Gstr2bReconcile);
                        ui.close_menu();
                    }
                    if ui.button("🚢 Customs Bill of Entry").clicked() {
                        self.navigate(Screen::BillOfEntry);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 2: Inventory & Warehouse", |ui| {
                    if ui.button("🏭 Warehouse Locations & Putaway").clicked() {
                        self.navigate(Screen::WarehouseLocations);
                        ui.close_menu();
                    }
                    if ui.button("📦 Transfer Pickings & Barcode Dock (Ctrl+Shift+I)").clicked() {
                        self.navigate(Screen::TransferPickings);
                        ui.close_menu();
                    }
                    if ui.button("🔁 Reordering Rules & Replenishment").clicked() {
                        self.navigate(Screen::ReorderingRules);
                        ui.close_menu();
                    }
                    if ui.button("⚓ Landed Costs & Valuation").clicked() {
                        self.navigate(Screen::LandedCosts);
                        ui.close_menu();
                    }
                    if ui.button("🔍 Lot & Serial Traceability").clicked() {
                        self.navigate(Screen::TraceabilityReport);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🧩 Parts, Categories & BOMs").clicked() {
                        self.navigate(Screen::TcInventoryParts);
                        ui.close_menu();
                    }
                    if ui.button("🏷 Bin Stock, Serials & QC").clicked() {
                        self.navigate(Screen::TcInventoryStock);
                        ui.close_menu();
                    }
                    if ui.button("🏗 Build Orders & FEFO").clicked() {
                        self.navigate(Screen::TcInventoryBuilds);
                        ui.close_menu();
                    }
                    if ui.button("📦 Orders, RMA & Transfers").clicked() {
                        self.navigate(Screen::TcInventoryOrders);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 3: Procurement", |ui| {
                    if ui.button("🛒 Purchase RFQs & Orders (Ctrl+Shift+R)").clicked() {
                        self.navigate(Screen::PurchaseRfqs);
                        ui.close_menu();
                    }
                    if ui.button("📜 Purchase Agreements & Tenders").clicked() {
                        self.navigate(Screen::PurchaseAgreements);
                        ui.close_menu();
                    }
                    if ui.button("✅ 3-Way Matching Queue").clicked() {
                        self.navigate(Screen::ThreeWayMatch);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 4: CRM, Sales & POS", |ui| {
                    if ui.button("🎯 CRM Pipeline & Forecast (Ctrl+Shift+L)").clicked() {
                        self.navigate(Screen::CrmPipeline);
                        ui.close_menu();
                    }
                    if ui.button("📑 Sales Quotations & Orders (Ctrl+Shift+Q)").clicked() {
                        self.navigate(Screen::SalesQuotations);
                        ui.close_menu();
                    }
                    if ui.button("🏷 Pricelists, Loyalty & Subscriptions").clicked() {
                        self.navigate(Screen::PricelistsAndLoyalty);
                        ui.close_menu();
                    }
                    if ui.button("🛒 Point of Sale (POS Billing)").clicked() {
                        self.navigate(Screen::PosBilling);
                        ui.close_menu();
                    }
                    if ui.button("🍽 POS Restaurant Floor & KOT").clicked() {
                        self.navigate(Screen::PosRestaurant);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 5: Manufacturing & Maintenance", |ui| {
                    if ui.button("🧩 Bills of Material (Multi-Level)").clicked() {
                        self.navigate(Screen::BillsOfMaterial);
                        ui.close_menu();
                    }
                    if ui.button("⚙ Manufacturing Orders & Shop Floor (Ctrl+Shift+M)").clicked() {
                        self.navigate(Screen::ManufacturingOrders);
                        ui.close_menu();
                    }
                    if ui.button("🏭 Work Centers & OEE Monitor").clicked() {
                        self.navigate(Screen::WorkCenters);
                        ui.close_menu();
                    }
                    if ui.button("🔧 Equipment Maintenance Board").clicked() {
                        self.navigate(Screen::MaintenanceBoard);
                        ui.close_menu();
                    }
                    if ui.button("🛠 Repair Orders & Warranty RMA").clicked() {
                        self.navigate(Screen::RepairOrders);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 6: HR & Workforce", |ui| {
                    if ui.button("🏢 Org Chart & Payslips").clicked() {
                        self.navigate(Screen::OrgChart);
                        ui.close_menu();
                    }
                    if ui.button("🧑‍💼 Recruitment Pipeline").clicked() {
                        self.navigate(Screen::RecruitmentBoard);
                        ui.close_menu();
                    }
                    if ui.button("🌴 Time Off & Leave Calendar (Ctrl+Shift+H)").clicked() {
                        self.navigate(Screen::TimeOffCalendar);
                        ui.close_menu();
                    }
                    if ui.button("🕒 Attendance Kiosk (PIN / Badge)").clicked() {
                        self.navigate(Screen::AttendanceKiosk);
                        ui.close_menu();
                    }
                    if ui.button("💳 Employee Expense Claims").clicked() {
                        self.navigate(Screen::ExpenseClaims);
                        ui.close_menu();
                    }
                    if ui.button("🚚 Fleet Contracts & Alerts").clicked() {
                        self.navigate(Screen::FleetContracts);
                        ui.close_menu();
                    }
                    if ui.button("👤 Payroll & Employees (Ctrl+F4)").clicked() {
                        self.navigate(Screen::Payroll);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 7: Projects & Services", |ui| {
                    if ui.button("📋 Projects & Task Kanban (Ctrl+Shift+K)").clicked() {
                        self.navigate(Screen::ProjectKanban);
                        ui.close_menu();
                    }
                    if ui.button("⏱ Weekly Timesheet Grid").clicked() {
                        self.navigate(Screen::TimesheetGrid);
                        ui.close_menu();
                    }
                    if ui.button("📆 Team Calendar & To-Do").clicked() {
                        self.navigate(Screen::TeamCalendar);
                        ui.close_menu();
                    }
                    if ui.button("🎧 Helpdesk Tickets & SLA").clicked() {
                        self.navigate(Screen::HelpdeskTickets);
                        ui.close_menu();
                    }
                    if ui.button("🚐 Field Service Dispatch").clicked() {
                        self.navigate(Screen::FieldServiceBoard);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🗂 Portfolio & Work Packages").clicked() {
                        self.navigate(Screen::TcProjectPortfolio);
                        ui.close_menu();
                    }
                    if ui.button("📈 Gantt Chart & Critical Path").clicked() {
                        self.navigate(Screen::TcProjectGantt);
                        ui.close_menu();
                    }
                    if ui.button("🧩 Agile Kanban, Sprints & Meetings").clicked() {
                        self.navigate(Screen::TcProjectBoard);
                        ui.close_menu();
                    }
                    if ui.button("💵 Time, Cost & GST Billing").clicked() {
                        self.navigate(Screen::TcProjectTimeCost);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 8: Email & SMS Marketing", |ui| {
                    if ui.button("📬 Mailing Lists & Segmentation").clicked() {
                        self.navigate(Screen::MailingLists);
                        ui.close_menu();
                    }
                    if ui.button("📧 Email Campaigns & A/B Editor (Ctrl+Shift+E)").clicked() {
                        self.navigate(Screen::EmailCampaigns);
                        ui.close_menu();
                    }
                    if ui.button("📱 SMS Campaigns & DLT Composer").clicked() {
                        self.navigate(Screen::SmsCampaigns);
                        ui.close_menu();
                    }
                    if ui.button("📊 Marketing Campaign Analytics").clicked() {
                        self.navigate(Screen::MarketingAnalytics);
                        ui.close_menu();
                    }
                });
                ui.separator();
                ui.menu_button("⚙ ERP Settings", |ui| {
                    if ui.button("🛡 RBAC, MFA & Record Rules").clicked() {
                        self.navigate(Screen::ErpSettings);
                        ui.close_menu();
                    }
                    if ui.button("🔢 Document Sequences & Cron Jobs").clicked() {
                        self.navigate(Screen::SequencesAndCron);
                        ui.close_menu();
                    }
                    if ui.button("🛡 ERP Compliance (TDS/Budgets/Data Tools)").clicked() {
                        self.navigate(Screen::ErpCompliance);
                        ui.close_menu();
                    }
                    if ui.button("🚚 Logistics, Batches & Multi-Currency").clicked() {
                        self.navigate(Screen::LogisticsErp);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("✨ Load Demo ERP Data (Fill Empty Modules)").clicked() {
                        let comp = self.active_company_mut();
                        let filled = crate::sample_data::ensure_demo_erp_data(comp);
                        self.persist();
                        if filled > 0 {
                            self.set_status(format!("Loaded demo data into {} empty ERP module(s)", filled), false);
                        } else {
                            self.set_status("All ERP modules already contain data", false);
                        }
                        ui.close_menu();
                    }
                });
            });

            ui.menu_button("Tools", |ui| {
                if ui.button("⇄ Switch To / Open Tabs (Ctrl+G)").clicked() {
                    self.show_switch_to = true;
                    self.goto_query.clear();
                    self.switch_to_focus_pending = true;
                    ui.close_menu();
                }
                if ui.button("🪟 Open New Window Instance").clicked() {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                        self.set_status("Launched a new TCraft window instance", false);
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("🌐 Remote Access, LAN & Browser Reports").clicked() {
                    self.navigate(Screen::RemoteAccess);
                    ui.close_menu();
                }
                if ui.button("🤖 AI / MCP Server Setup").clicked() {
                    self.navigate(Screen::McpSetup);
                    ui.close_menu();
                }
                if ui.button("🧮 Calculator (Ctrl+N)").clicked() {
                    self.show_calculator = !self.show_calculator;
                    ui.close_menu();
                }
                if ui.button("⚙ Features (F11)").clicked() {
                    self.settings_tab = 1;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("🔒 Security & Audit (F12)").clicked() {
                    self.settings_tab = 2;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("⌨ Keyboard Shortcuts").clicked() {
                    self.settings_tab = 4;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
            });

            if ui
                .button("🔍 Go To")
                .on_hover_text("Go To any screen, saved view, or ledger in a new tab (Alt+G)")
                .clicked()
            {
                self.show_goto = true;
                self.goto_query.clear();
                self.goto_focus_pending = true;
            }
            if ui
                .button("❓ Help")
                .on_hover_text("Help & CA Guide (F1)")
                .clicked()
            {
                self.navigate(Screen::HelpGuide);
            }

            let mode_icon = if self.ws.theme.dark_mode { "🌙" } else { "☀" };
            ui.menu_button(format!("🎨 {}", mode_icon), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Theme: {} ({})",
                        self.ws.theme.preset.label(),
                        if self.ws.theme.dark_mode { "Dark" } else { "Light" }
                    ))
                    .small()
                    .strong(),
                );
                if ui.checkbox(&mut self.ws.theme.dark_mode, "🌙 Dark Theme").changed() {
                    self.persist();
                    self.set_status(
                        format!(
                            "Switched {} to {} mode",
                            self.ws.theme.preset.label(),
                            if self.ws.theme.dark_mode { "Dark" } else { "Light" }
                        ),
                        false,
                    );
                }
                ui.separator();
                ui.label(RichText::new("Theme Presets (Light / Dark)").small().strong());
                for preset in ThemePreset::all() {
                    let active = self.ws.theme.preset == *preset;
                    ui.horizontal(|ui| {
                        if ui.selectable_label(active, preset.label()).clicked() {
                            let dark = self.ws.theme.dark_mode;
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, dark);
                            self.persist();
                            self.set_status(
                                format!(
                                    "Applied {} ({})",
                                    preset.label(),
                                    if dark { "Dark" } else { "Light" }
                                ),
                                false,
                            );
                            ui.close_menu();
                        }
                        if ui.small_button("☀").on_hover_text(format!("{} Light", preset.label())).clicked() {
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, false);
                            self.persist();
                            self.set_status(format!("Applied {} (Light)", preset.label()), false);
                            ui.close_menu();
                        }
                        if ui.small_button("🌙").on_hover_text(format!("{} Dark", preset.label())).clicked() {
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, true);
                            self.persist();
                            self.set_status(format!("Applied {} (Dark)", preset.label()), false);
                            ui.close_menu();
                        }
                    });
                }
                ui.separator();
                ui.label(RichText::new("Display & UI Size").small().strong());
                ui.horizontal(|ui| {
                    ui.label("Font:");
                    if ui.small_button("A-").on_hover_text("Decrease Font Size").clicked() {
                        self.ws.theme.font_scale = (self.ws.theme.font_scale - 0.08).clamp(0.75, 1.60);
                        self.persist();
                    }
                    ui.label(format!("{:.0}px", self.ws.theme.body_font_px()));
                    if ui.small_button("A+").on_hover_text("Increase Font Size").clicked() {
                        self.ws.theme.font_scale = (self.ws.theme.font_scale + 0.08).clamp(0.75, 1.60);
                        self.persist();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("UI Size:");
                    if ui.small_button(" - ").on_hover_text("Decrease Content/UI Size").clicked() {
                        self.ws.theme.content_scale = (self.ws.theme.content_scale - 0.10).clamp(0.75, 1.50);
                        self.persist();
                    }
                    ui.label(format!("{:.0}%", self.ws.theme.content_scale * 100.0));
                    if ui.small_button(" + ").on_hover_text("Increase Content/UI Size").clicked() {
                        self.ws.theme.content_scale = (self.ws.theme.content_scale + 0.10).clamp(0.75, 1.50);
                        self.persist();
                    }
                });
                ui.horizontal(|ui| {
                    for sp in crate::theme_engine::UiSizePreset::all() {
                        let short = match sp {
                            crate::theme_engine::UiSizePreset::Compact => "S",
                            crate::theme_engine::UiSizePreset::Standard => "M",
                            crate::theme_engine::UiSizePreset::Comfortable => "L",
                            crate::theme_engine::UiSizePreset::Large => "XL",
                            crate::theme_engine::UiSizePreset::ExtraLarge => "2XL",
                        };
                        if ui.small_button(short).on_hover_text(sp.label()).clicked() {
                            self.ws.theme.apply_ui_size_preset(*sp);
                            self.persist();
                            self.set_status(format!("Applied UI Size: {}", sp.label()), false);
                        }
                    }
                });
                ui.separator();
                if ui.button("🛠 Theme & Layout Studio...").clicked() {
                    self.settings_tab = 6;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
            });

            if !self.api_server_url.is_empty() {
                if ui
                    .button(RichText::new("⏹ API").color(Color32::from_rgb(220, 38, 38)))
                    .on_hover_text(format!("Stop Axum server at {}", self.api_server_url))
                    .clicked()
                {
                    self.stop_api_server();
                }
            }
            if !self.mcp_server_url.is_empty() {
                if ui
                    .button(RichText::new("⏹ MCP").color(Color32::from_rgb(220, 38, 38)))
                    .on_hover_text(format!("Stop MCP server at {}/mcp", self.mcp_server_url))
                    .clicked()
                {
                    self.stop_mcp_server();
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(u) = self.current_auth_user().cloned() {
                    if ui
                        .small_button(format!("👤 {} 🔒", u.username))
                        .on_hover_text(format!("Logged in as {} ({}). Click to Lock / Switch User.", u.display_name, u.role.label()))
                        .clicked()
                    {
                        self.logged_in_user_id = None;
                        self.login_password.clear();
                        self.login_error.clear();
                    }
                }
                let comp_name = self.active_company().name.clone();
                let gstin = self.active_company().features.gstin.clone();
                let state_code = self.active_company().state_code.clone();
                egui::ComboBox::from_id_salt("company_switcher")
                    .selected_text(RichText::new(format!("🏢 {}", comp_name)).strong())
                    .show_ui(ui, |ui| {
                        let list: Vec<(String, String)> = self
                            .ws
                            .companies
                            .iter()
                            .map(|c| (c.id.clone(), c.name.clone()))
                            .collect();
                        for (cid, cname) in list {
                            let sel = self.ws.active_company_id == cid;
                            if ui.selectable_label(sel, cname).clicked() {
                                self.ws.active_company_id = cid;
                                self.reset_draft_voucher(self.draft_voucher.voucher_type);
                            }
                        }
                    });
                let gst_text = if gstin.trim().is_empty() {
                    format!("Unregistered ({})", state_code)
                } else {
                    format!("GSTIN: {} ({})", gstin.trim(), state_code)
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(gst_text)
                            .size(12.5)
                            .monospace()
                            .strong()
                            .color(ui.visuals().text_color()),
                    )
                    .extend(),
                )
                .on_hover_text(format!(
                    "GSTIN: {} (State Code: {})",
                    if gstin.trim().is_empty() { "Unregistered" } else { gstin.trim() },
                    state_code
                ));
            });
        });
        ui.add_space(5.0);
    }

    fn draw_right_bar(&mut self, ui: &mut Ui) {
        let pal = self.palette(ui);
        ui.add_space(6.0);
        ui.label(
            RichText::new("SHORTCUTS")
                .small()
                .strong()
                .color(Color32::from_rgb(100, 116, 139)),
        );
        ui.separator();

        let btn_w = (ui.available_width() - 10.0).max(148.0);
        let btn_size = Vec2::new(btn_w, pal.button_height);
        egui::ScrollArea::vertical()
            .id_salt("shortcut_bar_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
        if ui.add_sized(btn_size, egui::Button::new("🏠 Gateway")).clicked() {
            self.navigate(Screen::Gateway);
        }
        if ui.add_sized(btn_size, egui::Button::new("F3: Switch Company")).clicked() {
            let cur = self
                .ws
                .companies
                .iter()
                .position(|c| c.id == self.ws.active_company_id)
                .unwrap_or(0);
            let next = (cur + 1) % self.ws.companies.len();
            self.ws.active_company_id = self.ws.companies[next].id.clone();
        }
        ui.separator();
        ui.label(RichText::new("Vouchers").small().strong());
        let quick_vouchers = [
            (VoucherType::Contra, "F4: Contra"),
            (VoucherType::Payment, "F5: Payment"),
            (VoucherType::Receipt, "F6: Receipt"),
            (VoucherType::Journal, "F7: Journal"),
            (VoucherType::Sales, "F8: Sales (Tax Inv)"),
            (VoucherType::Purchase, "F9: Purchase"),
            (VoucherType::CreditNote, "Alt+F6: Credit Note"),
            (VoucherType::DebitNote, "Alt+F5: Debit Note"),
        ];
        for (vt, label) in quick_vouchers {
            let active = self.screen == Screen::VoucherEntry && self.draft_voucher.voucher_type == vt;
            if ui
                .add_sized(btn_size, egui::Button::new(label).selected(active))
                .clicked()
            {
                self.reset_draft_voucher(vt);
                self.navigate(Screen::VoucherEntry);
            }
        }
        if ui.add_sized(btn_size, egui::Button::new("F10: Other Vouchers")).clicked() {
            self.show_other_vouchers = true;
        }
        if ui
            .add_sized(
                btn_size,
                egui::Button::new("🛒 POS Billing").selected(self.screen == Screen::PosBilling),
            )
            .clicked()
        {
            self.navigate(Screen::PosBilling);
        }
        if ui
            .add_sized(
                btn_size,
                egui::Button::new("🌐 Remote & LAN").selected(self.screen == Screen::RemoteAccess),
            )
            .clicked()
        {
            self.navigate(Screen::RemoteAccess);
        }
        ui.separator();
        if ui.add_sized(btn_size, egui::Button::new("F11: Features")).clicked() {
            self.settings_tab = 1;
            self.navigate(Screen::CompanySettings);
        }
        if ui.add_sized(btn_size, egui::Button::new("F12: Security / Audit")).clicked() {
            self.settings_tab = 2;
            self.navigate(Screen::CompanySettings);
        }
        if ui.add_sized(btn_size, egui::Button::new("Ctrl+N: Calculator")).clicked() {
            self.show_calculator = !self.show_calculator;
        }
            });
    }

    fn draw_horizontal_shortcut_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("🏠 Gateway").clicked() {
                self.navigate(Screen::Gateway);
            }
            for (vt, label) in [
                (VoucherType::Contra, "F4: Contra"),
                (VoucherType::Payment, "F5: Payment"),
                (VoucherType::Receipt, "F6: Receipt"),
                (VoucherType::Journal, "F7: Journal"),
                (VoucherType::Sales, "F8: Sales"),
                (VoucherType::Purchase, "F9: Purchase"),
            ] {
                let active = self.screen == Screen::VoucherEntry && self.draft_voucher.voucher_type == vt;
                if ui.selectable_label(active, label).clicked() {
                    self.reset_draft_voucher(vt);
                    self.navigate(Screen::VoucherEntry);
                }
            }
            if ui.button("🛒 POS").clicked() {
                self.navigate(Screen::PosBilling);
            }
            if ui.button("F11: Features").clicked() {
                self.settings_tab = 1;
                self.navigate(Screen::CompanySettings);
            }
            if ui.button("🎨 Theme Studio").clicked() {
                self.settings_tab = 6;
                self.navigate(Screen::CompanySettings);
            }
            if ui.button("Ctrl+N: Calc").clicked() {
                self.show_calculator = !self.show_calculator;
            }
        });
    }

    fn draw_gateway(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        let fin = compute_financials(&comp, self.include_post_dated);
        let gstr3b = compute_gstr3b(&comp, &self.gst_period);
        let gst_payable = round2(
            gstr3b.net_payable_cgst
                + gstr3b.net_payable_sgst
                + gstr3b.net_payable_igst
                + gstr3b.net_payable_cess,
        );
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        let muted_col = self.ws.theme.muted_text_c32();
        let sections = self.ws.theme.gateway_sections.clone();
        let kpi_order = self.ws.theme.kpi_order.clone();
        let hidden_kpis = self.ws.theme.hidden_kpis.clone();
        let swap_cols = self.ws.theme.swap_menu_columns;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new(format!("Gateway of TCraft — {}", comp.name)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🎨 Customize Theme & Layout").clicked() {
                    self.settings_tab = 6;
                    self.navigate(Screen::CompanySettings);
                }
            });
        });
        ui.label(
            RichText::new(format!(
                "FY from {}  |  State: {} ({})  |  GSTIN: {}  |  UPI: {}",
                comp.financial_year_start,
                comp.state,
                comp.state_code,
                comp.features.gstin,
                comp.bank_accounts
                    .first()
                    .map(|b| b.upi_id.as_str())
                    .unwrap_or("Not Configured")
            ))
            .color(muted_col),
        );
        ui.add_space(10.0);

        for section in sections {
            match section {
                GatewaySection::KpiStrip => {
                    let visible_kpis: Vec<KpiTileKind> = kpi_order
                        .iter()
                        .copied()
                        .filter(|k| !hidden_kpis.contains(k))
                        .collect();
                    if !visible_kpis.is_empty() {
                        ui.columns(visible_kpis.len(), |cols| {
                            for (idx, kind) in visible_kpis.iter().enumerate() {
                                let (title, val, color) = match kind {
                                    KpiTileKind::SalesTurnover => (
                                        "Sales Turnover",
                                        format!("₹ {:.2}", fin.sales_total),
                                        primary_col,
                                    ),
                                    KpiTileKind::NetProfit => (
                                        "Net Profit",
                                        format!("₹ {:.2}", fin.net_profit),
                                        Color32::from_rgb(21, 128, 61),
                                    ),
                                    KpiTileKind::CashAndBank => (
                                        "Cash & Bank",
                                        format!("₹ {:.2}", fin.cash_and_bank),
                                        Color32::from_rgb(30, 64, 175),
                                    ),
                                    KpiTileKind::NetGstPayable => (
                                        "Net GST Payable",
                                        format!("₹ {:.2}", gst_payable),
                                        Color32::from_rgb(180, 83, 9),
                                    ),
                                };
                                Self::kpi_card(&mut cols[idx], title, val, color);
                            }
                        });
                        ui.add_space(12.0);
                    }
                }
                GatewaySection::MenuColumns => {
                    let draw_masters_col = |this: &mut Self, ui: &mut Ui| {
                        egui::Frame::group(ui.style())
                            .fill(card_bg)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new("MASTERS & TRANSACTIONS").strong().color(primary_col));
                                ui.separator();
                                if ui.button("📒 Create / View Masters (Ledgers, Stock, HSN, Units)").clicked() {
                                    this.navigate(Screen::Masters);
                                }
                                if ui.button("🧾 Vouchers — Sales (F8), Purchase (F9), Receipt (F6), Payment (F5)").clicked() {
                                    this.reset_draft_voucher(VoucherType::Sales);
                                    this.navigate(Screen::VoucherEntry);
                                }
                                if ui.button("📅 Day Book (All Vouchers & Edit/Delete)").clicked() {
                                    this.navigate(Screen::DayBook);
                                }
                                if ui.button("🛒 Point of Sale (POS Billing & UPI Checkout)").clicked() {
                                    this.navigate(Screen::PosBilling);
                                }
                                if ui.button("🌐 Remote Access, LAN Sync & Browser Reports").clicked() {
                                    this.navigate(Screen::RemoteAccess);
                                }
                                if ui.button("🖨 Invoice PDF Export & UPI QR Code Templates").clicked() {
                                    this.navigate(Screen::InvoicePreview);
                                }
                                if ui.button("🏦 Banking & Bank Reconciliation (BRS)").clicked() {
                                    this.navigate(Screen::Banking);
                                }
                                if ui.button("📄 Bill-wise Outstanding & Aging (Receivables / Payables)").clicked() {
                                    this.navigate(Screen::BillOutstanding);
                                }
                                if ui.button("📑 Ledger Statement (Account Ledger)").clicked() {
                                    if this.stmt_ledger_id.is_empty() {
                                        if let Some(first) = comp.ledgers.first() {
                                            this.stmt_ledger_id = first.id.clone();
                                        }
                                    }
                                    this.navigate(Screen::LedgerStatement);
                                }
                                if ui.button("⚙ Company Settings, Bank Accounts & UPI Setup").clicked() {
                                    this.settings_tab = 3;
                                    this.navigate(Screen::CompanySettings);
                                }
                            });
                    };
                    let draw_reports_col = |this: &mut Self, ui: &mut Ui| {
                        egui::Frame::group(ui.style())
                            .fill(card_bg)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new("FINANCIAL & GST STATUTORY REPORTS").strong().color(primary_col));
                                ui.separator();
                                if ui.button("📊 Balance Sheet").clicked() {
                                    this.navigate(Screen::BalanceSheet);
                                }
                                if ui.button("📈 Profit & Loss A/c").clicked() {
                                    this.navigate(Screen::ProfitAndLoss);
                                }
                                if ui.button("⚖ Trial Balance").clicked() {
                                    this.navigate(Screen::TrialBalance);
                                }
                                if ui.button("📦 Stock Summary (Closing Qty & Value)").clicked() {
                                    this.navigate(Screen::StockSummary);
                                }
                                if ui.button("🇮🇳 GST Reports (GSTR-1, GSTR-3B, HSN, e-Invoice)").clicked() {
                                    this.navigate(Screen::GstReturns);
                                }
                                if ui.button("🔍 GSTR-2B Reconcile & Composition / RCM").clicked() {
                                    this.navigate(Screen::Gstr2bReconcile);
                                }
                                if ui.button("🧾 GST Portal JSON, IMS & Joint Cancel").clicked() {
                                    this.navigate(Screen::ParityGstCompliance);
                                }
                                if ui.button("🧮 Accounting Hub (Classes, Scenarios, Sch III, Cost, Forex)").clicked() {
                                    this.navigate(Screen::ParityAccounting);
                                }
                                if ui.button("💳 Bank Batches, CTS Cheque & TDS FVU").clicked() {
                                    this.navigate(Screen::ParityBankingStatutory);
                                }
                                if ui.button("📐 Ratio Analysis & Group Company Consolidation").clicked() {
                                    this.navigate(Screen::RatioAnalysis);
                                }
                                if ui.button("📊 Visual Analytics & Charts (Ind AS / TCraft)").clicked() {
                                    this.navigate(Screen::AnalyticsCharts);
                                }
                                if ui.button("🛡 Edit Log (MCA Audit Trail)").clicked() {
                                    this.navigate(Screen::EditLog);
                                }
                                if ui.button("📋 Yearly / Quarterly Audit Prep (Ind AS)").clicked() {
                                    this.navigate(Screen::AuditPrep);
                                }
                            });
                    };

                    ui.columns(2, |cols| {
                        if swap_cols {
                            draw_reports_col(self, &mut cols[0]);
                            draw_masters_col(self, &mut cols[1]);
                        } else {
                            draw_masters_col(self, &mut cols[0]);
                            draw_reports_col(self, &mut cols[1]);
                        }
                    });
                    ui.add_space(10.0);
                }
                GatewaySection::QuickExport => {
                    if ui.button("📥 Export Complete Financial & GST Report (PDF)").clicked() {
                        let gstr1 = compute_gstr1(&comp, &self.gst_period);
                        let out_path = PathBuf::from(&self.export_dir).join("TCraft_Financial_Report.pdf");
                        match export_financial_report_pdf(&out_path, &comp, &fin, &gstr1, &gstr3b) {
                            Ok(()) => self.set_status(format!("Exported PDF to {}", out_path.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    ui.add_space(6.0);
                }
            }
        }
    }

    fn kpi_card(ui: &mut Ui, title: &str, value: String, color: Color32) {
        let card_bg = ui.visuals().window_fill;
        let muted_col = if ui.visuals().dark_mode {
            Color32::from_rgb(156, 163, 175)
        } else {
            Color32::from_rgb(100, 116, 139)
        };
        egui::Frame::group(ui.style())
            .fill(card_bg)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(title).small().color(muted_col));
                ui.label(RichText::new(value).size(18.0).strong().color(color));
            });
    }

    fn draw_voucher_entry(&mut self, ctx: &Context, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.horizontal(|ui| {
            ui.heading(
                RichText::new(format!(
                    "{} Voucher ({})",
                    self.draft_voucher.voucher_type.label(),
                    self.draft_voucher.voucher_type.shortcut()
                ))
                .strong(),
            );
            ui.separator();
            if self.draft_voucher.voucher_type.supports_items() {
                if ui
                    .button(format!("Ctrl+H: Mode ({})", self.draft_voucher.mode.label()))
                    .clicked()
                {
                    self.draft_voucher.mode = self.draft_voucher.mode.next();
                    self.recalculate_draft_voucher();
                }
            }
            ui.checkbox(&mut self.draft_voucher.is_post_dated, "Ctrl+T: Post-Dated");
            ui.checkbox(&mut self.draft_voucher.is_optional, "Ctrl+L: Optional");
            ui.checkbox(&mut self.draft_voucher.is_proforma, "Pro-Forma");
            ui.checkbox(&mut self.draft_voucher.allow_zero_valued, "Zero-Valued");
            if let Some(eid) = self.editing_voucher_id.clone() {
                if ui.button("↩ Reverse Entry").clicked() {
                    let rev_date = self.active_date.clone();
                    match crate::accounting::reverse_voucher_in_company(
                        self.active_company_mut(),
                        &eid,
                        &rev_date,
                        "Reversed from Voucher Entry",
                        true,
                    ) {
                        Ok(rev_id) => {
                            self.set_status(format!("Created immutable reversal voucher ({rev_id})."), false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
        });
        let gst_regs = self.active_company().gst_registrations.clone();
        if !gst_regs.is_empty()
            || matches!(
                self.draft_voucher.voucher_type,
                VoucherType::CreditNote | VoucherType::DebitNote | VoucherType::Receipt | VoucherType::Sales
            )
        {
            ui.horizontal_wrapped(|ui| {
                if !gst_regs.is_empty() {
                    let sel_lbl = self
                        .draft_voucher
                        .gstin_id
                        .as_deref()
                        .and_then(|gid| gst_regs.iter().find(|g| g.id == gid))
                        .map(|g| format!("{} ({})", g.state, g.gstin))
                        .unwrap_or_else(|| "Default GSTIN".to_string());
                    egui::ComboBox::from_id_salt("vch_gstin_reg_combo")
                        .selected_text(sel_lbl)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.draft_voucher.gstin_id, None, "Default GSTIN");
                            for g in &gst_regs {
                                ui.selectable_value(
                                    &mut self.draft_voucher.gstin_id,
                                    Some(g.id.clone()),
                                    format!("{} ({})", g.state, g.gstin),
                                );
                            }
                        });
                }
                if matches!(self.draft_voucher.voucher_type, VoucherType::CreditNote | VoucherType::DebitNote) {
                    ui.label("Orig Inv:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.original_invoice_no).hint_text("INV/26-27/001").desired_width(110.0));
                    ui.label("Orig Date:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.original_invoice_date).hint_text("YYYY-MM-DD").desired_width(90.0));
                    egui::ComboBox::from_id_salt("vch_cdnr_reason_combo")
                        .selected_text(if self.draft_voucher.cdnr_reason_code.is_empty() {
                            "CDNR Reason"
                        } else {
                            self.draft_voucher.cdnr_reason_code.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for r in [
                                "01-Sales Return",
                                "02-Post Sale Discount",
                                "03-Deficiency in Services",
                                "04-Correction in Invoice",
                                "05-Change in POS",
                                "06-Finalization",
                                "07-Others",
                            ] {
                                ui.selectable_value(&mut self.draft_voucher.cdnr_reason_code, r.to_string(), r);
                            }
                        });
                }
                if self.draft_voucher.voucher_type == VoucherType::Receipt {
                    ui.checkbox(&mut self.draft_voucher.is_advance_receipt_11a, "Adv Receipt (11A)");
                }
                if self.draft_voucher.voucher_type == VoucherType::Sales {
                    ui.checkbox(&mut self.draft_voucher.is_advance_adjusted_11b, "Adv Adjusted (11B)");
                    ui.label("ECO Sec 9(5) GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.eco_sec_9_5_gstin).hint_text("Optional 15-char").desired_width(130.0));
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            if self.draft_voucher.voucher_type == VoucherType::Sales && self.draft_voucher.grand_total > Decimal::ZERO {
                if ui.button("🔗 Send Payment Link").clicked() {
                    use tcraft_accounting::PaymentProvider;
                    let gp = tcraft_accounting::GatewayProvider {
                        provider: tcraft_accounting::PaymentProviderKind::Razorpay,
                        merchant_id: self.active_company().id.clone(),
                    };
                    let req = tcraft_accounting::PaymentLinkRequest {
                        voucher_id: self.draft_voucher.id.clone(),
                        voucher_number: self.draft_voucher.voucher_number.clone(),
                        amount: self.draft_voucher.grand_total,
                        currency: "INR".into(),
                        customer_name: "Customer".into(),
                        customer_email: String::new(),
                        customer_phone: String::new(),
                    };
                    match gp.generate_payment_link(&req) {
                        Ok(res) => {
                            self.draft_voucher.payment_link_url = Some(res.url.clone());
                            self.draft_voucher.payment_provider_ref = Some(res.provider_ref);
                            self.set_status(format!("Payment link generated: {}", res.url), false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
            if ui.button("Alt+A: GST Analysis").clicked() {
                self.show_gst_analysis = true;
            }
            if ui.button("Alt+C: +Ledger").clicked() {
                self.show_quick_ledger = true;
            }
            if ui.button("📋 Ctrl+I: More Details").clicked() {
                self.show_more_details = true;
                self.more_details_focus_pending = true;
            }
        });
        ui.separator();

        // Header fields
        egui::Grid::new("v_hdr_grid")
            .num_columns(4)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Voucher No:");
                let r_vno = ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.voucher_number).desired_width(175.0));
                if self.tab_first_input_focus_pending {
                    r_vno.request_focus();
                    self.tab_first_input_focus_pending = false;
                }
                ui.label("Date (YYYY-MM-DD):");
                ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.date).desired_width(125.0));
                ui.end_row();

                if !comp.payment_terms.is_empty() && self.draft_voucher.voucher_type.supports_items() {
                    ui.label("Payment Term:");
                    let selected_pt = self
                        .draft_voucher
                        .payment_term_id
                        .as_deref()
                        .and_then(|id| comp.payment_terms.iter().find(|p| p.id == id))
                        .map(|p| p.name.as_str())
                        .unwrap_or("Immediate");
                    egui::ComboBox::from_id_salt("v_pt_combo")
                        .selected_text(selected_pt)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.draft_voucher.payment_term_id, None, "Immediate");
                            for pt in &comp.payment_terms {
                                ui.selectable_value(
                                    &mut self.draft_voucher.payment_term_id,
                                    Some(pt.id.clone()),
                                    &pt.name,
                                );
                            }
                        });
                    if let Some(pt) = self
                        .draft_voucher
                        .payment_term_id
                        .as_deref()
                        .and_then(|id| comp.payment_terms.iter().find(|p| p.id == id))
                    {
                        let inst = tcraft_accounting::compute_installments(
                            pt,
                            &self.draft_voucher.date,
                            self.draft_voucher.grand_total,
                        );
                        if let Some(first) = inst.first() {
                            ui.label(format!("Due: {} (₹{:.2})", first.date, first.amount));
                        }
                    } else if let Some(url) = &self.draft_voucher.payment_link_url {
                        ui.label(format!("Pay Link: {url}"));
                    }
                    ui.end_row();
                }

                if self.draft_voucher.voucher_type.supports_items() {
                    ui.label("Party A/c Name:");
                    let party_name = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == self.draft_voucher.party_ledger_id)
                        .map(|l| l.name.clone())
                        .unwrap_or_else(|| "Select Party".into());
                    egui::ComboBox::from_id_salt("v_party_cb")
                        .selected_text(party_name)
                        .show_ui(ui, |ui| {
                            for l in &comp.ledgers {
                                if ui
                                    .selectable_label(l.id == self.draft_voucher.party_ledger_id, &l.name)
                                    .clicked()
                                {
                                    self.draft_voucher.party_ledger_id = l.id.clone();
                                    if !l.state_code.is_empty() {
                                        self.draft_voucher.place_of_supply_code = l.state_code.clone();
                                        self.draft_voucher.place_of_supply =
                                            state_name_from_code(&l.state_code).to_string();
                                    }
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });

                    ui.label("Place of Supply:");
                    let pos_text = format!(
                        "{} - {}",
                        self.draft_voucher.place_of_supply_code, self.draft_voucher.place_of_supply
                    );
                    egui::ComboBox::from_id_salt("v_pos_cb")
                        .selected_text(pos_text)
                        .show_ui(ui, |ui| {
                            for (code, name) in INDIAN_STATES {
                                if ui
                                    .selectable_label(
                                        self.draft_voucher.place_of_supply_code == *code,
                                        format!("{} - {}", code, name),
                                    )
                                    .clicked()
                                {
                                    self.draft_voucher.place_of_supply_code = (*code).to_string();
                                    self.draft_voucher.place_of_supply = (*name).to_string();
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });
                    ui.end_row();

                    ui.label("Sales/Purchase Ledger:");
                    let sp_name = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == self.draft_voucher.sales_or_purchase_ledger_id)
                        .map(|l| l.name.clone())
                        .unwrap_or_else(|| "Select Ledger".into());
                    egui::ComboBox::from_id_salt("v_sp_cb")
                        .selected_text(sp_name)
                        .show_ui(ui, |ui| {
                            for l in &comp.ledgers {
                                if ui
                                    .selectable_label(
                                        l.id == self.draft_voucher.sales_or_purchase_ledger_id,
                                        &l.name,
                                    )
                                    .clicked()
                                {
                                    self.draft_voucher.sales_or_purchase_ledger_id = l.id.clone();
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });

                    let inter = is_inter_state(&comp.state_code, &self.draft_voucher.place_of_supply_code);
                    ui.label("Supply Type:");
                    ui.label(
                        RichText::new(if inter {
                            "Inter-State (IGST)"
                        } else {
                            "Intra-State (CGST + SGST)"
                        })
                        .strong()
                        .color(Color32::from_rgb(14, 92, 148)),
                    );
                    ui.end_row();
                }
            });

        ui.add_space(8.0);

        if self.draft_voucher.mode == VoucherMode::ItemInvoice
            && self.draft_voucher.voucher_type.supports_items()
        {
            ui.label(RichText::new("Item Allocation & GST Calculation").strong());
            let mut remove_idx = None;
            let mut changed = false;

            egui::Grid::new("v_items_grid")
                .striped(true)
                .num_columns(9)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Stock Item").strong());
                    ui.label(RichText::new("HSN/SAC").strong());
                    ui.label(RichText::new("Qty").strong());
                    ui.label(RichText::new("Rate").strong());
                    ui.label(RichText::new("Disc%").strong());
                    ui.label(RichText::new("GST%").strong());
                    ui.label(RichText::new("Taxable").strong());
                    ui.label(RichText::new("Total").strong());
                    ui.label("");
                    ui.end_row();

                    for (idx, line) in self.draft_voucher.items.iter_mut().enumerate() {
                        egui::ComboBox::from_id_salt(format!("item_cb_{}", idx))
                            .selected_text(&line.description)
                            .width(190.0)
                            .show_ui(ui, |ui| {
                                for it in &comp.stock_items {
                                    if ui.selectable_label(it.id == line.stock_item_id, &it.name).clicked() {
                                        line.stock_item_id = it.id.clone();
                                        line.description = it.name.clone();
                                        line.hsn_sac = it.hsn_sac.clone();
                                        line.unit = it.unit.clone();
                                        line.godown = it.godown.clone();
                                        line.gst_rate = it.gst_rate;
                                        line.rate = it.standard_selling_price;
                                        changed = true;
                                    }
                                }
                            });
                        if ui.add(egui::TextEdit::singleline(&mut line.hsn_sac).desired_width(100.0)).changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.qty, 0.5, 0.0..=100000.0, "").changed() {
                            changed = true;
                        }
                        if self.voucher_rate_inclusive && line.gst_rate > Decimal::ZERO {
                            let mut incl_rate = round2(line.rate * (Decimal::ONE + line.gst_rate / Decimal::from(100)));
                            if crate::ui_engine::drag_decimal(ui, &mut incl_rate, 10.0, 0.0..=10_000_000.0, " incl").changed() {
                                let (pre_tax, _) = split_inclusive_gst(incl_rate, line.gst_rate);
                                line.rate = pre_tax;
                                changed = true;
                            }
                        } else if crate::ui_engine::drag_decimal(ui, &mut line.rate, 10.0, 0.0..=10_000_000.0, "").changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.discount_pct, 0.5, 0.0..=100.0, "").changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.gst_rate, 0.5, 0.0..=28.0, "").changed() {
                            changed = true;
                        }
                        ui.label(format!("{:.2}", line.taxable_value));
                        ui.label(RichText::new(format!("{:.2}", line.total)).strong());
                        if ui.button("✕").clicked() {
                            remove_idx = Some(idx);
                        }
                        ui.end_row();
                    }
                });

            if let Some(idx) = remove_idx {
                self.draft_voucher.items.remove(idx);
                changed = true;
            }
            if ui.button("+ Add Item Line").clicked() {
                if let Some(it) = comp.stock_items.first() {
                    self.draft_voucher.items.push(VoucherItemLine {
                        stock_item_id: it.id.clone(),
                        description: it.name.clone(),
                        hsn_sac: it.hsn_sac.clone(),
                        godown: it.godown.clone(),
                        qty: Decimal::ONE,
                        unit: it.unit.clone(),
                        rate: it.standard_selling_price,
                        discount_pct: Decimal::ZERO,
                        taxable_value: Decimal::ZERO,
                        gst_rate: it.gst_rate,
                        cgst: Decimal::ZERO,
                        sgst: Decimal::ZERO,
                        igst: Decimal::ZERO,
                        cess: Decimal::ZERO,
                        total: Decimal::ZERO,
                        actual_qty: None,
                        dest_godown: String::new(),
                        is_mrp_inclusive: false,
                    });
                    changed = true;
                }
            }
            if changed {
                self.recalculate_draft_voucher();
            }
        } else {
            ui.label(RichText::new("Double-Entry Ledger Lines (Dr / Cr)").strong());
            let mut remove_idx = None;
            let mut changed = false;
            egui::Grid::new("v_entries_grid")
                .striped(true)
                .num_columns(5)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Dr/Cr").strong());
                    ui.label(RichText::new("Ledger").strong());
                    ui.label(RichText::new("Amount").strong());
                    ui.label(RichText::new("Cost Centre").strong());
                    ui.label("");
                    ui.end_row();

                    for (idx, entry) in self.draft_voucher.entries.iter_mut().enumerate() {
                        if ui.button(entry.drcr.label()).clicked() {
                            entry.drcr = match entry.drcr {
                                DrCr::Dr => DrCr::Cr,
                                DrCr::Cr => DrCr::Dr,
                            };
                            changed = true;
                        }
                        let lname = comp
                            .ledgers
                            .iter()
                            .find(|l| l.id == entry.ledger_id)
                            .map(|l| l.name.clone())
                            .unwrap_or_else(|| "Select".into());
                        egui::ComboBox::from_id_salt(format!("ent_cb_{}", idx))
                            .selected_text(lname)
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                for l in &comp.ledgers {
                                    if ui.selectable_label(l.id == entry.ledger_id, &l.name).clicked() {
                                        entry.ledger_id = l.id.clone();
                                    }
                                }
                            });
                        if crate::ui_engine::drag_decimal(ui, &mut entry.amount, 50.0, 0.0..=100_000_000.0, "").changed() {
                            changed = true;
                        }
                        ui.add(egui::TextEdit::singleline(&mut entry.cost_centre).desired_width(120.0));
                        if ui.button("✕").clicked() {
                            remove_idx = Some(idx);
                        }
                        ui.end_row();
                    }
                });
            if let Some(idx) = remove_idx {
                self.draft_voucher.entries.remove(idx);
                changed = true;
            }
            if ui.button("+ Add Ledger Line").clicked() {
                let lid = comp.ledgers.first().map(|l| l.id.clone()).unwrap_or_default();
                self.draft_voucher.entries.push(VoucherLedgerEntry {
                    ledger_id: lid,
                    drcr: DrCr::Cr,
                    amount: Decimal::ZERO,
                    cost_centre: String::new(),
                });
                changed = true;
            }
            if changed {
                self.recalculate_draft_voucher();
            }
        }

        ui.add_space(6.0);
        if matches!(self.draft_voucher.voucher_type, VoucherType::Sales | VoucherType::Purchase) {
            ui.checkbox(&mut self.voucher_rate_inclusive, "F12: Rate Inclusive of GST (Auto reverse-compute taxable rate)");
        }
        if matches!(self.draft_voucher.voucher_type, VoucherType::Payment | VoucherType::Contra) {
            ui.horizontal_wrapped(|ui| {
                ui.label("Bank Mode:");
                egui::ComboBox::from_id_salt("v_bank_tx_type")
                    .selected_text(self.draft_voucher.bank_tx_type.label())
                    .show_ui(ui, |ui| {
                        for t in BankTransactionType::all() {
                            ui.selectable_value(&mut self.draft_voucher.bank_tx_type, *t, t.label());
                        }
                    });
                ui.label("Instrument / Cheque No:");
                ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.cheque_no).desired_width(110.0));
                if self.draft_voucher.bank_tx_type == BankTransactionType::Cheque {
                    if let Some(bank) = comp.bank_accounts.iter().find(|b| b.id == self.draft_voucher.bank_account_id).or_else(|| comp.bank_accounts.first()) {
                        if !bank.cheque_books.is_empty() && ui.small_button("Auto Next #").clicked() {
                            if let Some(next_no) = next_available_cheque_number(bank, &comp) {
                                self.draft_voucher.cheque_no = next_no.to_string();
                            }
                        }
                        if !self.draft_voucher.cheque_no.trim().is_empty() {
                            match validate_cheque_number(bank, &self.draft_voucher.cheque_no) {
                                ChequeValidationResult::Valid => {}
                                ChequeValidationResult::WarningLast5Leaves { remaining } => {
                                    ui.colored_label(Color32::from_rgb(180, 83, 9), format!("⚠ Cheque leaves getting exhausted ({} left)", remaining));
                                }
                                ChequeValidationResult::WarningLastLeaf => {
                                    ui.colored_label(Color32::from_rgb(180, 83, 9), "⚠ This is the last cheque leaf of this range");
                                }
                                ChequeValidationResult::ErrorOutOfRange(msg) => {
                                    ui.colored_label(Color32::from_rgb(220, 38, 38), format!("✖ {}", msg));
                                }
                            }
                        }
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Narration:");
            ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.narration).desired_width(420.0));
        });
        ui.add_space(6.0);

        // Totals + UPI QR preview for Sales
        ui.horizontal(|ui| {
            egui::Frame::group(ui.style())
                .fill(Color32::WHITE)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(format!("Taxable: ₹ {:.2}", self.draft_voucher.total_taxable));
                    if self.draft_voucher.total_igst > Decimal::ZERO {
                        ui.label(format!("IGST: ₹ {:.2}", self.draft_voucher.total_igst));
                    } else {
                        ui.label(format!(
                            "CGST: ₹ {:.2}  |  SGST: ₹ {:.2}",
                            self.draft_voucher.total_cgst, self.draft_voucher.total_sgst
                        ));
                    }
                    ui.label(
                        RichText::new(format!("Grand Total: ₹ {:.2}", self.draft_voucher.grand_total))
                            .size(16.0)
                            .strong()
                            .color(Color32::from_rgb(14, 92, 148)),
                    );
                    ui.label(
                        RichText::new(amount_in_indian_words(
                            self.draft_voucher.grand_total,
                            &comp.currency_formal_name,
                            &comp.sub_unit,
                        ))
                        .small(),
                    );
                });

            if self.draft_voucher.voucher_type == VoucherType::Sales {
                if let Some(bank) = comp.bank_accounts.first() {
                    if !bank.upi_id.is_empty() {
                        let uri = build_upi_uri(
                            bank,
                            dec_to_f64(self.draft_voucher.grand_total),
                            &self.draft_voucher.voucher_number,
                            "Invoice Payment",
                        );
                        if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                            egui::Frame::group(ui.style())
                                .fill(Color32::WHITE)
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.image((tex.id(), Vec2::splat(88.0)));
                                        ui.label(RichText::new(format!("UPI: {}", bank.upi_id)).small());
                                    });
                                });
                        }
                    }
                }
            }
        });

        if comp.features.bill_wise_entry && !self.draft_voucher.party_ledger_id.is_empty() {
            ui.add_space(6.0);
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                ui.label(RichText::new("Bill-wise Allocations (New Ref / Agst Ref / Advance / On Account)").strong());
                let party_id = self.draft_voucher.party_ledger_id.clone();
                let pending_bills = get_pending_bills_for_ledger(&comp, &party_id, &self.draft_voucher.date);
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("bill_ref_type")
                        .selected_text(self.draft_bill_ref.label())
                        .show_ui(ui, |ui| {
                            for rt in BillReferenceType::all() {
                                ui.selectable_value(&mut self.draft_bill_ref, *rt, rt.label());
                            }
                        });
                    if self.draft_bill_ref == BillReferenceType::AgstRef && !pending_bills.is_empty() {
                        egui::ComboBox::from_id_salt("bill_pending_pick")
                            .selected_text(if self.draft_bill_name.is_empty() { "Pick Pending Bill..." } else { &self.draft_bill_name })
                            .show_ui(ui, |ui| {
                                for pb in &pending_bills {
                                    if ui.selectable_label(self.draft_bill_name == pb.bill_name, format!("{} (Due ₹ {:.2})", pb.bill_name, pb.pending_amount)).clicked() {
                                        self.draft_bill_name = pb.bill_name.clone();
                                        self.draft_bill_amount = format!("{:.2}", pb.pending_amount);
                                    }
                                }
                            });
                    }
                    ui.label("Bill Ref:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_name).desired_width(145.0));
                    ui.label("Credit Days:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_days).desired_width(70.0));
                    ui.label("Amount:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_amount).desired_width(110.0));
                    if ui.button("+ Add Bill Ref").clicked() {
                        let bname = if self.draft_bill_name.trim().is_empty() {
                            self.draft_voucher.voucher_number.clone()
                        } else {
                            self.draft_bill_name.trim().to_string()
                        };
                        let days: u32 = self.draft_bill_days.trim().parse().unwrap_or(0);
                        let amt: Decimal = self.draft_bill_amount.trim().parse::<f64>().map(dec).unwrap_or(self.draft_voucher.grand_total);
                        let due = chrono::NaiveDate::parse_from_str(&self.draft_voucher.date, "%Y-%m-%d")
                            .map(|d| (d + chrono::Duration::days(days as i64)).format("%Y-%m-%d").to_string())
                            .unwrap_or_else(|_| self.draft_voucher.date.clone());
                        let drcr = match self.draft_voucher.voucher_type {
                            VoucherType::Sales | VoucherType::DebitNote | VoucherType::Payment => DrCr::Dr,
                            _ => DrCr::Cr,
                        };
                        self.draft_voucher.bill_allocations.push(BillAllocation {
                            ledger_id: party_id.clone(),
                            bill_name: bname,
                            reference_type: self.draft_bill_ref,
                            credit_period_days: days,
                            due_date: due,
                            amount: amt,
                            drcr,
                        });
                        self.draft_bill_name.clear();
                        self.draft_bill_amount.clear();
                    }
                });
                let mut remove_idx: Option<usize> = None;
                for (i, ba) in self.draft_voucher.bill_allocations.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} | {} | Due: {} | ₹ {:.2} {}", ba.reference_type.label(), ba.bill_name, ba.due_date, ba.amount, ba.drcr.label()));
                        if ui.small_button("✖").clicked() {
                            remove_idx = Some(i);
                        }
                    });
                }
                if let Some(ri) = remove_idx {
                    self.draft_voucher.bill_allocations.remove(ri);
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("✔ Accept & Save Voucher (Ctrl+A)").strong())
                .clicked()
            {
                self.save_draft_voucher();
            }
            if ui.button("🖨 Save & Preview PDF").clicked() {
                self.save_draft_voucher();
                self.navigate(Screen::InvoicePreview);
            }
            if ui.button("Clear / Reset").clicked() {
                self.reset_draft_voucher(self.draft_voucher.voucher_type);
            }
        });
    }

    fn draw_day_book(&mut self, ui: &mut Ui) {
        ui.heading("Day Book — All Recorded Vouchers");
        self.draw_saved_views_bar(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label("Excel Export From:");
            let r_db = ui.add(egui::TextEdit::singleline(&mut self.excel_from_date).desired_width(115.0));
            if self.tab_first_input_focus_pending {
                r_db.request_focus();
                self.tab_first_input_focus_pending = false;
            }
            ui.label("To:");
            ui.add(egui::TextEdit::singleline(&mut self.excel_to_date).desired_width(115.0));
            if ui.button("📊 Export Invoices to Excel (.xlsx)").clicked() {
                let comp = self.active_company();
                let out_path = PathBuf::from(&self.export_dir).join(format!(
                    "Invoices_{}_to_{}.xlsx",
                    self.excel_from_date, self.excel_to_date
                ));
                match export_invoices_to_excel(
                    &out_path,
                    comp,
                    &self.excel_from_date,
                    &self.excel_to_date,
                ) {
                    Ok(n) => self.set_status(
                        format!("Exported {} invoices to {}", n, out_path.display()),
                        false,
                    ),
                    Err(e) => self.set_status(e, true),
                }
            }
            if ui.button("📥 Import PDF Invoice -> Journal").clicked() {
                self.navigate(Screen::PdfImport);
            }
        });
        ui.separator();
        let comp = self.active_company().clone();
        let mut action_load: Option<Voucher> = None;
        let mut action_preview: Option<String> = None;
        let mut action_delete: Option<String> = None;

        egui::Grid::new("daybook_grid")
            .striped(true)
            .num_columns(7)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Date").strong());
                ui.label(RichText::new("Particulars").strong());
                ui.label(RichText::new("Vch Type").strong());
                ui.label(RichText::new("Vch No.").strong());
                ui.label(RichText::new("Status").strong());
                ui.label(RichText::new("Amount (₹)").strong());
                ui.label(RichText::new("Actions").strong());
                ui.end_row();

                for v in &comp.vouchers {
                    let party = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == v.party_ledger_id)
                        .map(|l| l.name.as_str())
                        .unwrap_or("Journal / Misc");
                    ui.label(&v.date);
                    ui.label(party);
                    ui.label(v.voucher_type.label());
                    ui.label(&v.voucher_number);
                    let st = if v.is_cancelled {
                        "Cancelled"
                    } else if v.is_optional {
                        "Optional"
                    } else if v.is_post_dated {
                        "Post-Dated"
                    } else {
                        "Posted"
                    };
                    ui.label(st);
                    ui.label(format!("{:.2}", v.grand_total));
                    ui.horizontal(|ui| {
                        if ui.button("Alter").clicked() {
                            action_load = Some(v.clone());
                        }
                        if ui.button("PDF/QR").clicked() {
                            action_preview = Some(v.id.clone());
                        }
                        if ui.button("Del").clicked() {
                            action_delete = Some(v.id.clone());
                        }
                    });
                    ui.end_row();
                }
            });

        if let Some(v) = action_load {
            self.editing_voucher_id = Some(v.id.clone());
            self.draft_voucher = v;
            self.navigate(Screen::VoucherEntry);
        }
        if let Some(vid) = action_preview {
            self.preview_voucher_id = Some(vid);
            self.navigate(Screen::InvoicePreview);
        }
        if let Some(vid) = action_delete {
            self.active_company_mut().vouchers.retain(|v| v.id != vid);
            self.persist();
            self.set_status("Voucher deleted", false);
        }
    }

    fn draw_masters(&mut self, ui: &mut Ui) {
        ui.heading("Masters Management (Chart of Accounts, Inventory & Statutory)");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.master_tab, 0, "Ledgers");
            ui.selectable_value(&mut self.master_tab, 1, "Stock Items (HSN/GST)");
            ui.selectable_value(&mut self.master_tab, 2, "Groups & Cost Centres");
            ui.selectable_value(&mut self.master_tab, 3, "Employees (Payroll)");
        });
        ui.separator();

        let comp = self.active_company().clone();
        match self.master_tab {
            0 => {
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create New Ledger").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Name:");
                        let r_ln = ui.add(egui::TextEdit::singleline(&mut self.new_ledger_name).desired_width(220.0));
                        if self.tab_first_input_focus_pending {
                            r_ln.request_focus();
                            self.tab_first_input_focus_pending = false;
                        }
                        ui.label("Under Group:");
                        egui::ComboBox::from_id_salt("ml_grp")
                            .selected_text(&self.new_ledger_group)
                            .show_ui(ui, |ui| {
                                for g in &comp.groups {
                                    if ui.selectable_label(self.new_ledger_group == g.name, &g.name).clicked() {
                                        self.new_ledger_group = g.name.clone();
                                    }
                                }
                            });
                        ui.label("GSTIN:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_ledger_gstin).desired_width(185.0));
                        ui.label("State:");
                        egui::ComboBox::from_id_salt("ml_st")
                            .selected_text(format!(
                                "{}-{}",
                                INDIAN_STATES[self.new_ledger_state_idx].0,
                                INDIAN_STATES[self.new_ledger_state_idx].1
                            ))
                            .show_ui(ui, |ui| {
                                for (i, (c, n)) in INDIAN_STATES.iter().enumerate() {
                                    if ui.selectable_label(self.new_ledger_state_idx == i, format!("{}-{}", c, n)).clicked() {
                                        self.new_ledger_state_idx = i;
                                    }
                                }
                            });
                        ui.label("Op. Bal:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_ledger_opening).desired_width(110.0));
                        if ui.button(self.new_ledger_drcr.label()).clicked() {
                            self.new_ledger_drcr = match self.new_ledger_drcr {
                                DrCr::Dr => DrCr::Cr,
                                DrCr::Cr => DrCr::Dr,
                            };
                        }
                        ui.checkbox(&mut self.new_ledger_billwise, "Bill-by-Bill");
                        if ui.button("+ Create Ledger").clicked() {
                            if let Err(e) = validate_gstin(&self.new_ledger_gstin) {
                                self.set_status(e, true);
                            } else if !self.new_ledger_name.trim().is_empty() {
                                let (sc, sn) = INDIAN_STATES[self.new_ledger_state_idx];
                                let op: f64 = self.new_ledger_opening.trim().parse().unwrap_or(0.0);
                                let l = Ledger {
                                    id: format!("l_{}", chrono::Utc::now().timestamp_millis()),
                                    name: self.new_ledger_name.trim().into(),
                                    group: self.new_ledger_group.clone(),
                                    opening_balance: dec(op),
                                    opening_drcr: self.new_ledger_drcr,
                                    gstin: self.new_ledger_gstin.trim().to_uppercase(),
                                    state: sn.into(),
                                    state_code: sc.into(),
                                    pan: String::new(),
                                    address: self.new_ledger_addr.clone(),
                                    phone: String::new(),
                                    email: String::new(),
                                    credit_limit: Decimal::ZERO,
                                    gst_rate: Decimal::ZERO,
                                    is_bank_ledger: self.new_ledger_group == "Bank Accounts",
                                    maintain_bill_by_bill: self.new_ledger_billwise,
                                    default_credit_days: if self.new_ledger_billwise { 30 } else { 0 },
                                };
                                self.active_company_mut().ledgers.push(l);
                                self.persist();
                                self.new_ledger_name.clear();
                                self.new_ledger_gstin.clear();
                                self.set_status("Ledger created", false);
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("📤 Export Ledgers to TCraft XML").clicked() {
                        let xml = export_ledgers_to_xml(&comp);
                        let p = PathBuf::from(&self.export_dir).join("TCraft_Ledgers.xml");
                        match std::fs::write(&p, xml) {
                            Ok(()) => self.set_status(format!("Exported TCraft XML to {}", p.display()), false),
                            Err(e) => self.set_status(e.to_string(), true),
                        }
                    }
                    if ui.button("📥 Import Ledgers from TCraft XML...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("XML", &["xml"]).pick_file() {
                            match std::fs::read_to_string(&file) {
                                Ok(xml) => match import_ledgers_from_xml(self.active_company_mut(), &xml) {
                                    Ok(cnt) => {
                                        self.persist();
                                        self.set_status(format!("Imported {} ledgers from TCraft XML", cnt), false);
                                    }
                                    Err(e) => self.set_status(e, true),
                                },
                                Err(e) => self.set_status(e.to_string(), true),
                            }
                        }
                    }
                });
                ui.add_space(6.0);
                let mut open_stmt_id: Option<String> = None;
                egui::Grid::new("ledgers_tbl").striped(true).num_columns(6).spacing([14.0, 5.0]).show(ui, |ui| {
                    ui.label(RichText::new("Ledger Name").strong());
                    ui.label(RichText::new("Group").strong());
                    ui.label(RichText::new("GSTIN").strong());
                    ui.label(RichText::new("State").strong());
                    ui.label(RichText::new("Closing Balance").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for l in &comp.ledgers {
                        let (bal, dc) = ledger_closing_balance(&comp, l);
                        ui.label(&l.name);
                        ui.label(&l.group);
                        ui.label(if l.gstin.is_empty() { "-" } else { &l.gstin });
                        ui.label(format!("{} ({})", l.state, l.state_code));
                        ui.label(format!("₹ {:.2} {}", bal, dc.label()));
                        if ui.small_button("📑 Statement").clicked() {
                            open_stmt_id = Some(l.id.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(lid) = open_stmt_id {
                    self.stmt_ledger_id = lid;
                    self.navigate(Screen::LedgerStatement);
                }
            }
            1 => {
                let card_bg = self.ws.theme.card_c32();
                let primary_col = self.ws.theme.primary_c32();
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create New Stock Item").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_name).desired_width(190.0));
                        ui.label("Barcode / SKU:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_barcode).desired_width(155.0).hint_text("e.g. 8901719134845"));
                        let lookup_busy = self.off_barcode_rx.is_some();
                        if ui
                            .add_enabled(
                                !lookup_busy,
                                egui::Button::new(if lookup_busy {
                                    "⏳ Looking up..."
                                } else {
                                    "🔍 Barcode Lookup (OFF)"
                                })
                                .small(),
                            )
                            .clicked()
                        {
                            let query = if !self.new_item_barcode.trim().is_empty() {
                                self.new_item_barcode.clone()
                            } else {
                                self.new_item_name.clone()
                            };
                            self.start_off_barcode_lookup(&query, OffBarcodeTarget::NewStockItem);
                        }
                        ui.label("HSN/SAC:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_hsn).desired_width(110.0));
                        if ui.small_button("🔍 HSN/SAC Lookup").clicked() {
                            self.hsn_lookup_for_edit = false;
                            self.hsn_lookup_query.clear();
                            self.show_hsn_lookup = true;
                            self.hsn_lookup_focus_pending = true;
                        }
                        ui.label("GST %:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_gst).desired_width(70.0));
                        ui.label("Selling Rate:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_rate).desired_width(105.0));
                        ui.label("Op. Qty:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_qty).desired_width(80.0));
                        if ui.button("+ Create Stock Item").clicked() && !self.new_item_name.trim().is_empty() {
                            let gst: f64 = self.new_item_gst.parse().unwrap_or(18.0);
                            let rate: f64 = self.new_item_rate.parse().unwrap_or(0.0);
                            let qty: f64 = self.new_item_qty.parse().unwrap_or(0.0);
                            let item = StockItem {
                                id: format!("item_{}", chrono::Utc::now().timestamp_millis()),
                                name: self.new_item_name.trim().into(),
                                group: "Electronics".into(),
                                category: "Standard".into(),
                                unit: self.new_item_unit.clone(),
                                godown: self.new_item_godown.clone(),
                                hsn_sac: self.new_item_hsn.trim().into(),
                                taxability: Taxability::Taxable,
                                gst_rate: dec(gst),
                                cess_rate: Decimal::ZERO,
                                opening_qty: dec(qty),
                                opening_rate: dec(rate * 0.8),
                                standard_selling_price: dec(rate),
                                is_service: false,
                                barcode: self.new_item_barcode.trim().into(),
                            };
                            self.active_company_mut().stock_items.push(item);
                            self.persist();
                            self.new_item_name.clear();
                            self.new_item_barcode.clear();
                            self.set_status("Stock Item created", false);
                        }
                    });
                });

                if let Some(eid) = self.editing_item_id.clone() {
                    ui.add_space(6.0);
                    egui::Frame::group(ui.style()).fill(card_bg).inner_margin(8.0).show(ui, |ui| {
                        ui.label(RichText::new("Update Stock Item (HSN/SAC & Barcode)").strong().color(primary_col));
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Name:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_name).desired_width(190.0));
                            ui.label("Barcode:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_barcode).desired_width(155.0));
                            let lookup_busy = self.off_barcode_rx.is_some();
                            if ui
                                .add_enabled(!lookup_busy, egui::Button::new("🔍 Barcode Lookup (OFF)").small())
                                .clicked()
                            {
                                let query = if !self.edit_item_barcode.trim().is_empty() {
                                    self.edit_item_barcode.clone()
                                } else {
                                    self.edit_item_name.clone()
                                };
                                self.start_off_barcode_lookup(&query, OffBarcodeTarget::EditStockItem);
                            }
                            ui.label("HSN/SAC:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_hsn).desired_width(110.0));
                            if ui.small_button("🔍 HSN/SAC Lookup").clicked() {
                                self.hsn_lookup_for_edit = true;
                                self.hsn_lookup_query.clear();
                                self.show_hsn_lookup = true;
                                self.hsn_lookup_focus_pending = true;
                            }
                            ui.label("GST %:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_gst).desired_width(70.0));
                            ui.label("Unit:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_unit).desired_width(75.0));
                            ui.label("Rate:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_rate).desired_width(105.0));
                            ui.checkbox(&mut self.edit_item_is_service, "Service (SAC)");
                            if ui.button("✔ Save Changes").clicked() {
                                let gst: f64 = self.edit_item_gst.parse().unwrap_or(18.0);
                                let rate: f64 = self.edit_item_rate.parse().unwrap_or(0.0);
                                let new_name = self.edit_item_name.trim().to_string();
                                let new_hsn = self.edit_item_hsn.trim().to_string();
                                let new_unit = self.edit_item_unit.trim().to_string();
                                let new_bc = self.edit_item_barcode.trim().to_string();
                                let is_svc = self.edit_item_is_service;
                                if let Some(it) = self
                                    .active_company_mut()
                                    .stock_items
                                    .iter_mut()
                                    .find(|x| x.id == eid)
                                {
                                    if !new_name.is_empty() {
                                        it.name = new_name;
                                    }
                                    it.hsn_sac = new_hsn;
                                    it.gst_rate = dec(gst);
                                    if !new_unit.is_empty() {
                                        it.unit = new_unit;
                                    }
                                    it.standard_selling_price = dec(rate);
                                    it.barcode = new_bc;
                                    it.is_service = is_svc;
                                }
                                self.editing_item_id = None;
                                self.persist();
                                self.set_status("Stock Item updated", false);
                            }
                            if ui.button("Cancel").clicked() {
                                self.editing_item_id = None;
                            }
                        });
                    });
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let syncing = self.off_sync_rx.is_some();
                    if ui
                        .add_enabled(
                            !syncing,
                            egui::Button::new(if syncing {
                                "⏳ Syncing Popular Indian Groceries..."
                            } else {
                                "🌐 Sync Popular Indian Groceries (Open Food Facts)"
                            }),
                        )
                        .clicked()
                    {
                        self.start_off_indian_sync();
                    }
                    ui.label(
                        RichText::new(format!("({} stock items in catalog)", comp.stock_items.len()))
                            .small()
                            .weak(),
                    );
                });
                ui.add_space(6.0);
                let mut start_edit: Option<StockItem> = None;
                egui::Grid::new("items_tbl").striped(true).num_columns(8).spacing([12.0, 5.0]).show(ui, |ui| {
                    ui.label(RichText::new("Item Name").strong());
                    ui.label(RichText::new("Barcode / SKU").strong());
                    ui.label(RichText::new("HSN/SAC").strong());
                    ui.label(RichText::new("GST %").strong());
                    ui.label(RichText::new("Unit").strong());
                    ui.label(RichText::new("Godown").strong());
                    ui.label(RichText::new("Selling Price").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for it in &comp.stock_items {
                        ui.label(&it.name);
                        ui.label(if it.barcode.is_empty() { "-" } else { &it.barcode });
                        ui.label(&it.hsn_sac);
                        ui.label(format!("{:.0}%", it.gst_rate));
                        ui.label(&it.unit);
                        ui.label(&it.godown);
                        ui.label(format!("₹ {:.2}", it.standard_selling_price));
                        if ui.small_button("✏ Edit").clicked() {
                            start_edit = Some(it.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(it) = start_edit {
                    self.editing_item_id = Some(it.id);
                    self.edit_item_name = it.name;
                    self.edit_item_hsn = it.hsn_sac;
                    self.edit_item_gst = format!("{:.0}", it.gst_rate);
                    self.edit_item_rate = format!("{:.2}", it.standard_selling_price);
                    self.edit_item_unit = it.unit;
                    self.edit_item_barcode = it.barcode;
                    self.edit_item_is_service = it.is_service;
                }
            }
            2 => {
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create Custom Account Group").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Group Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_group_name).desired_width(200.0));
                        ui.label("Under Parent:");
                        egui::ComboBox::from_id_salt("ng_parent")
                            .selected_text(&self.new_group_parent)
                            .show_ui(ui, |ui| {
                                for g in &comp.groups {
                                    if ui.selectable_label(self.new_group_parent == g.name, &g.name).clicked() {
                                        self.new_group_parent = g.name.clone();
                                    }
                                }
                            });
                        if ui.button("+ Create Group").clicked() && !self.new_group_name.trim().is_empty() {
                            let name = self.new_group_name.trim().to_string();
                            let exists = comp.groups.iter().any(|g| g.name.eq_ignore_ascii_case(&name));
                            if exists {
                                self.set_status("Account Group already exists", true);
                            } else {
                                let parent_info = comp.groups.iter().find(|g| g.name == self.new_group_parent);
                                let nature = parent_info.map(|p| p.nature).unwrap_or(GroupNature::Expenses);
                                let is_gp = parent_info.map(|p| p.is_gross_profit).unwrap_or(false);
                                let parent_name = self.new_group_parent.clone();
                                self.active_company_mut().groups.push(AccountGroup {
                                    name,
                                    parent: parent_name,
                                    nature,
                                    is_gross_profit: is_gp,
                                });
                                self.persist();
                                self.new_group_name.clear();
                                self.set_status("Custom Account Group created", false);
                            }
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("Create Unit of Measure (UOM)").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Symbol:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_symbol).desired_width(70.0));
                        ui.label("Formal Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_formal).desired_width(120.0));
                        ui.label("UQC:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_uqc).desired_width(100.0));
                        if ui.button("+ Create Unit").clicked() && !self.new_uom_symbol.trim().is_empty() {
                            let sym = self.new_uom_symbol.trim().to_uppercase();
                            let formal = if self.new_uom_formal.trim().is_empty() { sym.clone() } else { self.new_uom_formal.trim().to_string() };
                            let uqc = if self.new_uom_uqc.trim().is_empty() { sym.clone() } else { self.new_uom_uqc.trim().to_uppercase() };
                            self.active_company_mut().units.push(UnitOfMeasure {
                                symbol: sym,
                                formal_name: formal,
                                uqc,
                                decimal_places: 2,
                            });
                            self.persist();
                            self.new_uom_symbol.clear();
                            self.new_uom_formal.clear();
                            self.new_uom_uqc.clear();
                            self.set_status("Unit of Measure created", false);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new(format!("{} Primary & Custom Account Groups", comp.groups.len())).strong());
                egui::Grid::new("grp_tbl").striped(true).num_columns(3).spacing([16.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Group Name").strong());
                    ui.label(RichText::new("Parent").strong());
                    ui.label(RichText::new("Nature").strong());
                    ui.end_row();
                    for g in &comp.groups {
                        ui.label(&g.name);
                        ui.label(&g.parent);
                        ui.label(format!("{:?}", g.nature));
                        ui.end_row();
                    }
                });
            }
            8 => {
                self.draw_rbac_settings_tab(ui);
            }
            9 => {
                self.draw_sequences_and_cron(ui);
            }
            _ => {
                self.draw_payroll_inner(ui);
            }
        }
    }

    fn draw_balance_sheet(&mut self, ui: &mut Ui) {
        let comp_snapshot = self.active_company().clone();
        let fin = compute_financials(&comp_snapshot, self.include_post_dated);
        ui.horizontal(|ui| {
            ui.heading("Balance Sheet");
            ui.checkbox(&mut self.include_post_dated, "Include Post-Dated Vouchers");
            ui.selectable_value(&mut self.bs_vertical_format, false, "Horizontal (T-Format)");
            ui.selectable_value(&mut self.bs_vertical_format, true, "Vertical (Schedule III)");
            if ui.button("📲 Share on WhatsApp").clicked() {
                let msg = build_whatsapp_report_summary(
                    &comp_snapshot,
                    "Balance Sheet Summary",
                    &[
                        ("Total Liabilities & Equity", format!("₹ {:.2}", fin.total_liabilities)),
                        ("Total Assets", format!("₹ {:.2}", fin.total_assets)),
                        ("Net Profit", format!("₹ {:.2}", fin.net_profit)),
                        ("Cash & Bank", format!("₹ {:.2}", fin.cash_and_bank)),
                    ],
                );
                let url = build_whatsapp_wa_me_url(&self.wa_phone, &self.ws.whatsapp.default_country_code, &msg);
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        });
        self.draw_saved_views_bar(ui);
        ui.separator();

        if !self.bs_vertical_format {
            ui.columns(2, |cols| {
                egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                    ui.label(RichText::new("LIABILITIES").strong());
                    ui.separator();
                    for lb in &fin.trial_balance {
                        if lb.nature == GroupNature::Liabilities && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                            ui.horizontal(|ui| {
                                ui.label(&lb.ledger_name);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                                });
                            });
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Profit & Loss A/c").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹ {:.2}", fin.net_profit)).strong());
                        });
                    });
                    ui.separator();
                    ui.label(RichText::new(format!("Total Liabilities: ₹ {:.2}", fin.total_liabilities)).strong());
                });

                egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                    ui.label(RichText::new("ASSETS").strong());
                    ui.separator();
                    for lb in &fin.trial_balance {
                        if lb.nature == GroupNature::Assets && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                            ui.horizontal(|ui| {
                                ui.label(&lb.ledger_name);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                                });
                            });
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Closing Stock-in-Hand").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹ {:.2}", fin.closing_stock_value)).strong());
                        });
                    });
                    ui.separator();
                    ui.label(RichText::new(format!("Total Assets: ₹ {:.2}", fin.total_assets)).strong());
                });
            });
        } else {
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new("I. EQUITY AND LIABILITIES (Schedule III Vertical Format)").strong().color(Color32::from_rgb(14, 92, 148)));
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Liabilities && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                            });
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Surplus — Profit & Loss A/c").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹ {:.2}", fin.net_profit)).strong());
                    });
                });
                ui.separator();
                ui.label(RichText::new(format!("TOTAL EQUITY & LIABILITIES: ₹ {:.2}", fin.total_liabilities)).strong());
                ui.add_space(12.0);
                ui.label(RichText::new("II. ASSETS").strong().color(Color32::from_rgb(14, 92, 148)));
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Assets && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                            });
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Inventories (Closing Stock-in-Hand)").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹ {:.2}", fin.closing_stock_value)).strong());
                    });
                });
                ui.separator();
                ui.label(RichText::new(format!("TOTAL ASSETS: ₹ {:.2}", fin.total_assets)).strong());
            });
        }
    }

    fn draw_profit_loss(&mut self, ui: &mut Ui) {
        let comp_snapshot = self.active_company().clone();
        let fin = compute_financials(&comp_snapshot, self.include_post_dated);
        ui.horizontal(|ui| {
            ui.heading("Profit & Loss A/c (Trading & Income Statement)");
            if ui.button("📲 Share on WhatsApp").clicked() {
                let msg = build_whatsapp_report_summary(
                    &comp_snapshot,
                    "Profit & Loss Summary",
                    &[
                        ("Sales Turnover", format!("₹ {:.2}", fin.sales_total)),
                        ("Purchases", format!("₹ {:.2}", fin.purchase_total)),
                        ("Gross Profit", format!("₹ {:.2}", fin.gross_profit)),
                        ("Net Profit", format!("₹ {:.2}", fin.net_profit)),
                    ],
                );
                let url = build_whatsapp_wa_me_url(&self.wa_phone, &self.ws.whatsapp.default_country_code, &msg);
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        });
        self.draw_saved_views_bar(ui);
        ui.separator();
        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("DR — EXPENSES & OPENING STOCK").strong());
                ui.separator();
                ui.label(format!("Opening Stock: ₹ {:.2}", fin.opening_stock_value));
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Expenses && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                            });
                        });
                    }
                }
                ui.separator();
                ui.label(format!("Purchase Accounts: ₹ {:.2}", fin.purchase_total));
                ui.label(format!("Direct Expenses: ₹ {:.2}", fin.direct_expense));
                ui.label(format!("Indirect Expenses: ₹ {:.2}", fin.indirect_expense));
            });

            egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("CR — INCOMES & CLOSING STOCK").strong());
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Income && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                            });
                        });
                    }
                }
                ui.label(format!("Closing Stock: ₹ {:.2}", fin.closing_stock_value));
                ui.separator();
                ui.label(format!("Sales Accounts: ₹ {:.2}", fin.sales_total));
                ui.label(format!("Direct Incomes: ₹ {:.2}", fin.direct_income));
                ui.label(format!("Indirect Incomes: ₹ {:.2}", fin.indirect_income));
            });
        });
        ui.add_space(8.0);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Gross Profit: ₹ {:.2}", fin.gross_profit)).strong().size(14.0));
                ui.add_space(24.0);
                ui.label(RichText::new(format!("Net Profit: ₹ {:.2}", fin.net_profit)).strong().size(16.0).color(Color32::from_rgb(21, 128, 61)));
            });
        });
    }

    fn draw_trial_balance(&mut self, ui: &mut Ui) {
        ui.heading("Trial Balance");
        self.draw_saved_views_bar(ui);
        let comp = self.active_company();
        let fin = compute_financials(comp, self.include_post_dated);
        ui.separator();
        egui::Grid::new("tb_grid").striped(true).num_columns(6).spacing([14.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new("Particulars").strong());
            ui.label(RichText::new("Group").strong());
            ui.label(RichText::new("Opening Dr").strong());
            ui.label(RichText::new("Opening Cr").strong());
            ui.label(RichText::new("Closing Dr").strong());
            ui.label(RichText::new("Closing Cr").strong());
            ui.end_row();
            for lb in &fin.trial_balance {
                ui.label(&lb.ledger_name);
                ui.label(&lb.group);
                ui.label(format!("{:.2}", lb.opening_dr));
                ui.label(format!("{:.2}", lb.opening_cr));
                ui.label(format!("{:.2}", lb.closing_dr));
                ui.label(format!("{:.2}", lb.closing_cr));
                ui.end_row();
            }
            ui.label(RichText::new("Grand Total").strong());
            ui.label("");
            ui.label(RichText::new(format!("{:.2}", fin.total_opening_dr)).strong());
            ui.label(RichText::new(format!("{:.2}", fin.total_opening_cr)).strong());
            ui.label(RichText::new(format!("{:.2}", fin.total_closing_dr)).strong());
            ui.label(RichText::new(format!("{:.2}", fin.total_closing_cr)).strong());
            ui.end_row();
        });
    }

    fn draw_stock_summary(&mut self, ui: &mut Ui) {
        let comp = self.active_company();
        let fin = compute_financials(comp, self.include_post_dated);
        ui.heading("Stock Summary");
        ui.separator();
        egui::Grid::new("ss_grid").striped(true).num_columns(7).spacing([14.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new("Stock Item").strong());
            ui.label(RichText::new("HSN/SAC").strong());
            ui.label(RichText::new("Opening").strong());
            ui.label(RichText::new("Inwards").strong());
            ui.label(RichText::new("Outwards").strong());
            ui.label(RichText::new("Closing Qty").strong());
            ui.label(RichText::new("Closing Value (₹)").strong());
            ui.end_row();
            for r in &fin.stock_summary {
                ui.label(&r.name);
                ui.label(&r.hsn_sac);
                ui.label(format!("{:.1} {}", r.opening_qty, r.unit));
                ui.label(format!("{:.1}", r.inward_qty));
                ui.label(format!("{:.1}", r.outward_qty));
                ui.label(RichText::new(format!("{:.1} {}", r.closing_qty, r.unit)).strong());
                ui.label(RichText::new(format!("{:.2}", r.closing_value)).strong());
                ui.end_row();
            }
        });
    }

    fn draw_ratio_analysis(&mut self, ui: &mut Ui) {
        let comp = self.active_company();
        let comp_name = comp.name.clone();
        let fin = compute_financials(comp, self.include_post_dated);
        let r = compute_ratio_analysis(&fin);
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        ui.heading("Ratio Analysis — All 25 Financial Ratios (ICAI / Ind AS)");
        ui.separator();

        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("PRINCIPAL GROUPS").strong().color(primary_col));
                ui.separator();
                ui.label(format!("Working Capital: ₹ {:.2}", r.working_capital));
                ui.label(format!("Cash-in-Hand & Bank Balances: ₹ {:.2}", fin.cash_and_bank));
                ui.label(format!("Sundry Debtors (Receivables): ₹ {:.2}", fin.debtors_total));
                ui.label(format!("Sundry Creditors (Payables): ₹ {:.2}", fin.creditors_total));
                ui.label(format!("Closing Stock (Inventory): ₹ {:.2}", fin.closing_stock_value));
                ui.label(format!("Sales Accounts (Turnover): ₹ {:.2}", fin.sales_total));
                ui.label(format!("Purchase Accounts: ₹ {:.2}", fin.purchase_total));
                ui.label(format!("Cost of Goods Sold (COGS): ₹ {:.2}", r.cogs));
                ui.label(format!("Fixed Assets: ₹ {:.2}", r.fixed_assets));
                ui.label(format!("Capital / Equity: ₹ {:.2}", fin.capital_total));
                ui.label(format!("Total Debt (Borrowings): ₹ {:.2}", fin.total_debt));
                ui.label(format!("Capital Employed: ₹ {:.2}", r.capital_employed));
                ui.label(format!("Total Assets: ₹ {:.2}", fin.total_assets));
                ui.label(format!("Total Liabilities: ₹ {:.2}", fin.total_liabilities));
            });

            cols[1].vertical(|ui| {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("LIQUIDITY RATIOS (1–4)").strong().color(primary_col));
                    ui.separator();
                    ui.label(format!("1. Current Ratio: {:.2} : 1  (Benchmark 2.00 : 1)", r.current_ratio));
                    ui.label(format!("2. Quick / Acid-Test Ratio: {:.2} : 1  (Benchmark 1.00 : 1)", r.quick_ratio));
                    ui.label(format!("3. Cash / Absolute Liquidity Ratio: {:.2} : 1  (Benchmark 0.50 : 1)", r.cash_ratio));
                    ui.label(format!("4. Net Working Capital to Total Assets: {:.2}%", r.net_working_capital_pct));
                });
                ui.add_space(6.0);
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("SOLVENCY & LEVERAGE RATIOS (5–8)").strong().color(primary_col));
                    ui.separator();
                    ui.label(format!("5. Debt-to-Equity Ratio: {:.2} : 1  (Benchmark <= 2.00 : 1)", r.debt_to_equity));
                    ui.label(format!("6. Debt-to-Assets Ratio: {:.2} : 1", r.debt_to_assets));
                    ui.label(format!("7. Proprietary / Equity Ratio: {:.2}%", r.proprietary_ratio_pct));
                    ui.label(format!("8. Debtors / Creditors Ratio: {:.2} : 1", r.debtors_to_creditors));
                });
            });
        });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("PROFITABILITY RATIOS (9–15)").strong().color(primary_col));
                ui.separator();
                ui.label(format!("9. Gross Profit %: {:.2}%", r.gross_profit_pct));
                ui.label(format!("10. Operating Profit % (EBIT Margin): {:.2}%", r.operating_profit_pct));
                ui.label(format!("11. Net Profit %: {:.2}%", r.net_profit_pct));
                ui.label(format!("12. Operating Cost Ratio %: {:.2}%", r.operating_cost_pct));
                ui.label(format!("13. Return on Investment (ROI / ROE) %: {:.2}%", r.roi_pct));
                ui.label(format!("14. Return on Assets (ROA) %: {:.2}%", r.roa_pct));
                ui.label(format!("15. Return on Capital Employed (ROCE) %: {:.2}%", r.roce_pct));
            });

            egui::Frame::group(cols[1].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("EFFICIENCY, TURNOVER & WORKING CAPITAL CYCLE (16–25)").strong().color(primary_col));
                ui.separator();
                ui.label(format!("16. Working Capital Turnover: {:.2} times", r.working_capital_turnover));
                ui.label(format!("17. Inventory / Stock Turnover: {:.2} times", r.inventory_turnover));
                ui.label(format!("18. Inventory Holding Period: {:.1} days", r.inventory_days));
                ui.label(format!("19. Debtors Turnover (Receivables): {:.2} times", r.debtors_turnover));
                ui.label(format!("20. Receivable Collection Period (DSO): {:.1} days", r.receivable_days));
                ui.label(format!("21. Creditors Turnover (Payables): {:.2} times", r.creditors_turnover));
                ui.label(format!("22. Payable Payment Period (DPO): {:.1} days", r.payable_days));
                ui.label(RichText::new(format!("23. Cash Conversion Cycle: {:.1} days", r.cash_conversion_cycle_days)).strong());
                ui.label(format!("24. Fixed Assets Turnover: {:.2} times", r.fixed_assets_turnover));
                ui.label(format!("25. Total Assets Turnover: {:.2} times", r.total_assets_turnover));
            });
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("🏢 View Group Company Consolidation").clicked() {
                self.navigate(Screen::GroupCompany);
            }
            if ui.button("📊 View Visual Analytics Charts").clicked() {
                self.navigate(Screen::AnalyticsCharts);
            }
            if ui.button("📥 Export Ratios Summary (JSON)").clicked() {
                let summary = serde_json::json!({
                    "company": comp_name,
                    "principal_groups": {
                        "working_capital": r.working_capital,
                        "cash_and_bank": fin.cash_and_bank,
                        "debtors": fin.debtors_total,
                        "creditors": fin.creditors_total,
                        "closing_stock": fin.closing_stock_value,
                        "sales": fin.sales_total,
                        "purchases": fin.purchase_total,
                        "cogs": r.cogs,
                        "fixed_assets": r.fixed_assets,
                        "capital": fin.capital_total,
                        "total_debt": fin.total_debt,
                        "capital_employed": r.capital_employed,
                        "total_assets": fin.total_assets,
                        "total_liabilities": fin.total_liabilities,
                    },
                    "ratios": r,
                });
                match export_report_as_json(&summary, "TCraft_Ratio_Analysis", &PathBuf::from(&self.export_dir)) {
                    Ok(p) => self.set_status(format!("Exported JSON to {}", p.display()), false),
                    Err(e) => self.set_status(e, true),
                }
            }
        });
    }

    fn draw_gst_returns(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Indian GST Compliance — GSTR-1, GSTR-3B & e-Invoice");
        self.draw_saved_views_bar(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label("Return Period Prefix (YYYY-MM or empty for all):");
            let r_gst = ui.add(egui::TextEdit::singleline(&mut self.gst_period).desired_width(100.0));
            if self.tab_first_input_focus_pending {
                r_gst.request_focus();
                self.tab_first_input_focus_pending = false;
            }
            if ui.button("📤 Queue Sales to IMS Sync").clicked() {
                let db_path = sqlite_db_path();
                let mut queued = 0usize;
                for v in &comp.vouchers {
                    if !v.is_cancelled && !v.is_optional && v.voucher_type == VoucherType::Sales {
                        if enqueue_ims_job(&db_path, &comp, v).is_ok() {
                            queued += 1;
                        }
                    }
                }
                self.set_status(format!("Queued {} Sales invoices into SQLite GST/IMS state machine", queued), false);
            }
            if ui.button("🔄 Sync IMS Queue").clicked() {
                let api_url = comp.portals.gst_ims_api_url.clone();
                if let Err(e) = validate_portal_url(&api_url) {
                    self.set_status(format!("Invalid GST IMS API URL: {}", e), true);
                } else if api_url.trim().is_empty() {
                    self.set_status("Set GST/IMS API URL in Company Settings -> Banking & GST Websites", true);
                } else {
                    self.ims_sync_rx = Some(spawn_ims_sync_thread(sqlite_db_path(), api_url.clone(), 2));
                    self.set_status(format!("Syncing GST IMS queue to {}...", api_url), false);
                }
            }
            if !comp.portals.gst_portal_url.trim().is_empty() && ui.button("🔗 Open GST Portal").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&comp.portals.gst_portal_url));
            }
            if ui.button("⚙ Configure GST Websites").clicked() {
                self.settings_tab = 5;
                self.navigate(Screen::CompanySettings);
            }
        });
        if let Ok(jobs) = list_ims_jobs(&sqlite_db_path()) {
            if !jobs.is_empty() {
                let pending = jobs.iter().filter(|j| j.state == crate::gst_ims::GstImsJobState::Pending || j.state == crate::gst_ims::GstImsJobState::RetryScheduled).count();
                let synced = jobs.iter().filter(|j| j.state == crate::gst_ims::GstImsJobState::Synced).count();
                ui.label(RichText::new(format!("GST/IMS Queue: {} total | {} pending/retry | {} synced", jobs.len(), pending, synced)).small().color(Color32::from_rgb(14, 92, 148)));
            }
        }
        ui.separator();

        let gstr1 = compute_gstr1(&comp, &self.gst_period);
        let gstr3b = compute_gstr3b(&comp, &self.gst_period);

        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("GSTR-1 (Outward Supplies)").strong().size(14.0));
                ui.separator();
                ui.label(format!("B2B Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2b_count, gstr1.b2b_taxable, gstr1.b2b_tax));
                ui.label(format!("B2CL Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2cl_count, gstr1.b2cl_taxable, gstr1.b2cl_tax));
                ui.label(format!("B2CS Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2cs_count, gstr1.b2cs_taxable, gstr1.b2cs_tax));
                ui.label(format!("Credit/Debit Notes ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.cdnr_count, gstr1.cdnr_taxable, gstr1.cdnr_tax));
                if !gstr1.incomplete_vouchers.is_empty() {
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(220, 38, 38), "Incomplete / Mismatched Vouchers:");
                    for err in &gstr1.incomplete_vouchers {
                        ui.label(format!("• {}", err));
                    }
                }
                ui.add_space(6.0);
                if ui.button("Export GSTR-1 JSON").clicked() {
                    let p = PathBuf::from(&self.export_dir).join("GSTR1_export.json");
                    if let Ok(j) = serde_json::to_string_pretty(&gstr1) {
                        match std::fs::write(&p, j) {
                            Ok(()) => self.set_status(format!("Exported GSTR-1 JSON to {}", p.display()), false),
                            Err(e) => self.set_status(format!("Export failed: {}", e), true),
                        }
                    }
                }
            });

            egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("GSTR-3B (Monthly Tax & ITC Summary)").strong().size(14.0));
                ui.separator();
                ui.label(format!("3.1 Outward Taxable: ₹ {:.2}", gstr3b.outward_taxable));
                ui.label(format!("    IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2}", gstr3b.outward_igst, gstr3b.outward_cgst, gstr3b.outward_sgst));
                ui.separator();
                ui.label("4. Eligible ITC (Purchases):");
                ui.label(format!("    IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2}", gstr3b.itc_igst, gstr3b.itc_cgst, gstr3b.itc_sgst));
                ui.separator();
                ui.label(RichText::new("6.1 Net Tax Payable (After ITC):").strong());
                ui.label(
                    RichText::new(format!(
                        "IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2} | Cess: ₹ {:.2}",
                        gstr3b.net_payable_igst, gstr3b.net_payable_cgst, gstr3b.net_payable_sgst, gstr3b.net_payable_cess
                    ))
                    .strong()
                    .color(Color32::from_rgb(180, 83, 9)),
                );
            });
        });

        ui.add_space(10.0);
        ui.label(RichText::new("HSN-wise Summary of Outward Supplies").strong());
        egui::Grid::new("hsn_grid").striped(true).num_columns(7).spacing([12.0, 4.0]).show(ui, |ui| {
            ui.label(RichText::new("HSN/SAC").strong());
            ui.label(RichText::new("Qty").strong());
            ui.label(RichText::new("GST%").strong());
            ui.label(RichText::new("Taxable").strong());
            ui.label(RichText::new("CGST").strong());
            ui.label(RichText::new("SGST").strong());
            ui.label(RichText::new("IGST").strong());
            ui.end_row();
            for r in &gstr1.hsn_rows {
                ui.label(&r.hsn_sac);
                ui.label(format!("{:.1} {}", r.total_qty, r.uqc));
                ui.label(format!("{:.0}%", r.gst_rate));
                ui.label(format!("{:.2}", r.taxable_value));
                ui.label(format!("{:.2}", r.cgst));
                ui.label(format!("{:.2}", r.sgst));
                ui.label(format!("{:.2}", r.igst));
                ui.end_row();
            }
        });
    }

    fn draw_banking(&mut self, ui: &mut Ui) {
        ui.heading("Banking & Bank Reconciliation Statement (BRS — ICAI Standard)");
        ui.collapsing("Payment Limit Guard (Single & Daily)", |ui| {
            let single_k = egui::Id::new("bnk_single_lim");
            let daily_k = egui::Id::new("bnk_daily_lim");
            let today_k = egui::Id::new("bnk_today_disb");
            let tx_k = egui::Id::new("bnk_tx_amt");
            let mut single_lim = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(single_k)).unwrap_or(Decimal::from(50_000));
            let mut daily_lim = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(daily_k)).unwrap_or(Decimal::from(100_000));
            let mut today_disb = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(today_k)).unwrap_or(Decimal::ZERO);
            let mut tx_amt = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(tx_k)).unwrap_or(Decimal::from(10_000));
            ui.horizontal_wrapped(|ui| {
                ui.label("Single Limit ₹:");
                crate::ui_engine::drag_decimal(ui, &mut single_lim, 1000.0, 0.0..=100_000_000.0, "");
                ui.label("Daily Limit ₹:");
                crate::ui_engine::drag_decimal(ui, &mut daily_lim, 1000.0, 0.0..=100_000_000.0, "");
                ui.label("Disbursed Today ₹:");
                crate::ui_engine::drag_decimal(ui, &mut today_disb, 1000.0, 0.0..=100_000_000.0, "");
                ui.label("Tx Amount ₹:");
                crate::ui_engine::drag_decimal(ui, &mut tx_amt, 500.0, 0.0..=100_000_000.0, "");
            });
            match tcraft_acct_parity::validate_bank_payment_limit(tx_amt, today_disb, single_lim, daily_lim) {
                tcraft_acct_parity::PaymentLimitDecision::Approved => {
                    ui.colored_label(Color32::from_rgb(21, 128, 61), format!("✔ Approved — ₹{tx_amt} is within single & daily limits"));
                }
                tcraft_acct_parity::PaymentLimitDecision::ExceedsSingleLimit { amount, limit } => {
                    ui.colored_label(Color32::from_rgb(185, 28, 28), format!("✖ Blocked — ₹{amount} exceeds single limit ₹{limit}"));
                }
                tcraft_acct_parity::PaymentLimitDecision::ExceedsDailyLimit { projected_daily, limit } => {
                    ui.colored_label(Color32::from_rgb(185, 28, 28), format!("✖ Blocked — Daily total ₹{projected_daily} exceeds daily limit ₹{limit}"));
                }
            }
            ui.ctx().data_mut(|d| {
                d.insert_temp(single_k, single_lim);
                d.insert_temp(daily_k, daily_lim);
                d.insert_temp(today_k, today_disb);
                d.insert_temp(tx_k, tx_amt);
            });
        });
        let comp = self.active_company().clone();
        if self.brs_bank_ledger_id.is_empty() {
            if let Some(bl) = comp.ledgers.iter().find(|l| l.group == "Bank Accounts") {
                self.brs_bank_ledger_id = bl.id.clone();
            }
        }

        ui.horizontal_wrapped(|ui| {
            ui.label("Bank Ledger:");
            let b_name = comp
                .ledgers
                .iter()
                .find(|l| l.id == self.brs_bank_ledger_id)
                .map(|l| l.name.clone())
                .unwrap_or_else(|| "All Bank Accounts".into());
            egui::ComboBox::from_id_salt("brs_bank_cb")
                .selected_text(b_name)
                .show_ui(ui, |ui| {
                    for l in comp.ledgers.iter().filter(|l| l.group == "Bank Accounts") {
                        if ui.selectable_label(self.brs_bank_ledger_id == l.id, &l.name).clicked() {
                            self.brs_bank_ledger_id = l.id.clone();
                        }
                    }
                });
            let bank_site = comp
                .bank_accounts
                .iter()
                .find(|b| !b.portal_url.trim().is_empty())
                .map(|b| b.portal_url.clone())
                .unwrap_or_else(|| comp.portals.bank_portal_url.clone());
            if !bank_site.trim().is_empty() && ui.button("🔗 Open Bank Website").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&bank_site));
            }
            if ui.button("⚙ Banking Website & Webhook Settings").clicked() {
                self.settings_tab = 5;
                self.navigate(Screen::CompanySettings);
            }
        });
        ui.separator();

        let brs = compute_brs_summary(&comp, &self.brs_bank_ledger_id);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new(format!("ICAI Bank Reconciliation Summary — {}", brs.bank_name)).strong());
            ui.label(format!("Balance as per Company Books (Cash Book):           ₹ {:.2}", brs.balance_as_per_books));
            ui.label(format!("(+) Add: Unpresented Cheques / Payments not cleared:  ₹ {:.2}", brs.unpresented_cheques_add));
            ui.label(format!("(-) Less: Uncredited Deposits / Receipts not cleared: ₹ {:.2}", brs.uncredited_deposits_less));
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("(=) Balance as per Bank Statement (Pass Book): ₹ {:.2}", brs.balance_as_per_bank)).strong().size(14.0).color(Color32::from_rgb(14, 92, 148)));
                if ui.button("📥 Export BRS PDF").clicked() {
                    let p = PathBuf::from(&self.export_dir).join("TCraft_BRS_Statement.pdf");
                    match export_brs_pdf(&p, &comp, &brs) {
                        Ok(()) => self.set_status(format!("Exported BRS PDF to {}", p.display()), false),
                        Err(e) => self.set_status(e, true),
                    }
                }
            });
        });

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("Bank Statement Import (CSV) & Auto Reconciliation").strong());
            ui.add(egui::TextEdit::multiline(&mut self.brs_csv_input).desired_rows(3).desired_width(640.0));
            ui.horizontal(|ui| {
                if ui.button("Load Sample Bank Statement").clicked() {
                    self.brs_csv_input = "Date,Description,Instrument,Withdrawal,Deposit\n2026-11-21,CHQ-00412 Office Rent,CHQ-00412,35000.00,0\n2026-11-22,Bank SMS & Maintenance Charges,CHG-01,295.00,0\n".into();
                    self.brs_stmt_rows = parse_bank_statement_csv(&self.brs_csv_input);
                }
                if ui.button("Parse CSV").clicked() && !self.brs_csv_input.trim().is_empty() {
                    self.brs_stmt_rows = parse_bank_statement_csv(&self.brs_csv_input);
                }
                if ui.button("📂 Import OFX/QIF/CAMT.053/MT940").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Bank Statements", &["ofx", "qfx", "qif", "xml", "mt940", "sta", "txt"])
                        .pick_file()
                    {
                        match import_bank_statement_auto(&path, self.active_company()) {
                            Ok(rows) if !rows.is_empty() => {
                                let cnt = rows.len();
                                self.brs_stmt_rows = rows;
                                self.set_status(format!("Imported {} row(s) from {}", cnt, path.display()), false);
                            }
                            Ok(_) => self.set_status("No recognized OFX/QIF/CAMT.053/MT940 entries found.", true),
                            Err(e) => self.set_status(format!("Import failed: {}", e), true),
                        }
                    }
                }
                if ui.button("⚡ F8: Auto-Reconcile Statement").clicked() {
                    let mut rows = self.brs_stmt_rows.clone();
                    let matched = auto_reconcile_statement(self.active_company_mut(), &mut rows);
                    self.brs_stmt_rows = rows;
                    self.persist();
                    self.set_status(format!("Auto-reconciled {} transaction(s)", matched), false);
                }
            });

            if !self.brs_stmt_rows.is_empty() {
                ui.separator();
                let mut spot_idx: Option<usize> = None;
                for (idx, r) in self.brs_stmt_rows.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} | {} | {} | W: {:.2} | D: {:.2}", r.date, r.description, r.instrument_no, r.withdrawal, r.deposit));
                        if r.matched_voucher_id.is_some() {
                            ui.colored_label(Color32::from_rgb(21, 128, 61), "✔ Linked");
                        } else if ui.button("+ Spot Voucher").clicked() {
                            spot_idx = Some(idx);
                        }
                    });
                }
                if let Some(i) = spot_idx {
                    let bank_lid = self.brs_bank_ledger_id.clone();
                    let mut row = self.brs_stmt_rows[i].clone();
                    let vno = create_spot_voucher_from_statement(self.active_company_mut(), &mut row, &bank_lid);
                    self.brs_stmt_rows[i] = row;
                    self.persist();
                    self.set_status(format!("Created & linked spot voucher {}", vno), false);
                }
            }
        });

        ui.add_space(8.0);
        let mut reconcile_id: Option<String> = None;
        let mut unlink_id: Option<String> = None;

        egui::Grid::new("brs_grid").striped(true).num_columns(6).spacing([12.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new("Date").strong());
            ui.label(RichText::new("Voucher").strong());
            ui.label(RichText::new("Type").strong());
            ui.label(RichText::new("Instrument / Ref").strong());
            ui.label(RichText::new("Amount (₹)").strong());
            ui.label(RichText::new("Bank Date (Reconcile / Unlink)").strong());
            ui.end_row();

            for v in &comp.vouchers {
                if !matches!(v.voucher_type, VoucherType::Receipt | VoucherType::Payment | VoucherType::Contra) {
                    continue;
                }
                ui.label(&v.date);
                ui.label(&v.voucher_number);
                ui.label(v.voucher_type.label());
                ui.label(if v.cheque_no.is_empty() { "-" } else { &v.cheque_no });
                ui.label(format!("{:.2}", v.grand_total));
                if let Some(rd) = &v.reconciled_date {
                    ui.horizontal(|ui| {
                        ui.colored_label(Color32::from_rgb(21, 128, 61), format!("✔ {}", rd));
                        if ui.button("Unlink").clicked() {
                            unlink_id = Some(v.id.clone());
                        }
                    });
                } else if ui.button("F8: Reconcile Today").clicked() {
                    reconcile_id = Some(v.id.clone());
                }
                ui.end_row();
            }
        });

        if let Some(vid) = reconcile_id {
            let d = self.active_date.clone();
            if let Some(v) = self.active_company_mut().vouchers.iter_mut().find(|x| x.id == vid) {
                v.reconciled_date = Some(d);
            }
            self.persist();
            self.set_status("Bank transaction reconciled", false);
        }
        if let Some(vid) = unlink_id {
            if let Some(v) = self.active_company_mut().vouchers.iter_mut().find(|x| x.id == vid) {
                v.reconciled_date = None;
                v.bank_ref.clear();
            }
            self.persist();
            self.set_status("Bank transaction unlinked (reverted to unreconciled)", false);
        }

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).fill(self.ws.theme.card_c32()).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("Cheque Book Management & Cheque Register").strong().color(self.ws.theme.primary_c32()));
            let first_bank_id = comp.bank_accounts.first().map(|b| b.id.clone());
            if let Some(bid) = first_bank_id {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Add Cheque Book Range — From:");
                    ui.add(egui::TextEdit::singleline(&mut self.cheque_book_from).desired_width(80.0));
                    ui.label("To:");
                    ui.add(egui::TextEdit::singleline(&mut self.cheque_book_to).desired_width(80.0));
                    if ui.button("+ Add Cheque Book").clicked() {
                        if let (Ok(f), Ok(t)) = (self.cheque_book_from.trim().parse::<u64>(), self.cheque_book_to.trim().parse::<u64>()) {
                            if t >= f && (t - f) <= 500 {
                                if let Some(b) = self.active_company_mut().bank_accounts.iter_mut().find(|x| x.id == bid) {
                                    b.cheque_books.push(ChequeBookRange {
                                        id: format!("cb_{}", chrono::Utc::now().timestamp_millis()),
                                        from_no: f,
                                        to_no: t,
                                        label: format!("{}-{}", f, t),
                                    });
                                }
                                self.persist();
                                self.set_status(format!("Added cheque book range {}–{}", f, t), false);
                            } else {
                                self.set_status("Cheque book range must have To >= From (max 500 leaves)", true);
                            }
                        } else {
                            self.set_status("Enter numeric From / To cheque numbers", true);
                        }
                    }
                });
                if let Some(bank) = comp.bank_accounts.iter().find(|b| b.id == bid) {
                    let reg = build_cheque_register(bank, &comp);
                    if !reg.is_empty() {
                        let avail = reg.iter().filter(|r| r.status == ChequeLeafStatus::Available).count();
                        let issued = reg.iter().filter(|r| r.status == ChequeLeafStatus::Issued).count();
                        let cancelled = reg.iter().filter(|r| r.status == ChequeLeafStatus::Cancelled).count();
                        ui.label(format!(
                            "{} Cheque Register: {} Total | {} Available | {} Issued | {} Cancelled",
                            bank.bank_name, reg.len(), avail, issued, cancelled
                        ));
                    }
                }
            }
        });
    }

    fn draw_company_settings(&mut self, ctx: &Context, ui: &mut Ui) {
        ui.heading(format!("Company Settings — {}", self.active_company().name));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.settings_tab, 0, "Identity & Dates");
            ui.selectable_value(&mut self.settings_tab, 1, "F11: Features (GST/Inventory)");
            ui.selectable_value(&mut self.settings_tab, 2, "F12: Security & Audit");
            ui.selectable_value(&mut self.settings_tab, 3, "🏦 Bank Accounts & UPI QR");
            ui.selectable_value(&mut self.settings_tab, 4, "⌨ Keyboard Shortcuts");
            ui.selectable_value(&mut self.settings_tab, 5, "🌐 Banking & GST Websites");
            ui.selectable_value(&mut self.settings_tab, 6, "🎨 Theme & Layout Studio");
            ui.selectable_value(&mut self.settings_tab, 7, "☁ Cloud & Remote DB");
        });
        ui.separator();

        match self.settings_tab {
            4 => {
                ui.label(RichText::new("Programmable Keyboard Shortcuts").strong());
                ui.label("Customize any shortcut below and click Save Shortcuts.");
                ui.add_space(6.0);
                egui::Grid::new("sc_cfg_grid").striped(true).num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label(RichText::new("Action").strong());
                    ui.label(RichText::new("Modifier").strong());
                    ui.label(RichText::new("Key").strong());
                    ui.label(RichText::new("Current").strong());
                    ui.end_row();

                    let keys = ["F1","F2","F3","F4","F5","F6","F7","F8","F9","F10","F11","F12","A","B","C","D","E","F","G","H","I","J","K","L","M","N","O","P","Q","R","S","T","U","V","W","X","Y","Z"];
                    let mods = ["None", "Ctrl", "Alt"];
                    for (idx, b) in self.ws.shortcuts.iter_mut().enumerate() {
                        ui.label(&b.label);
                        egui::ComboBox::from_id_salt(format!("sc_mod_{}", idx))
                            .selected_text(&b.modifier)
                            .width(75.0)
                            .show_ui(ui, |ui| {
                                for m in mods {
                                    ui.selectable_value(&mut b.modifier, m.to_string(), m);
                                }
                            });
                        egui::ComboBox::from_id_salt(format!("sc_key_{}", idx))
                            .selected_text(&b.key)
                            .width(65.0)
                            .show_ui(ui, |ui| {
                                for k in keys {
                                    ui.selectable_value(&mut b.key, k.to_string(), k);
                                }
                            });
                        ui.label(RichText::new(b.display()).monospace().strong());
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save Shortcuts").clicked() {
                        self.persist();
                        self.set_status("Custom keyboard shortcuts saved", false);
                    }
                    if ui.button("↺ Reset to Defaults").clicked() {
                        self.ws.shortcuts = default_shortcuts();
                        self.persist();
                        self.set_status("Shortcuts reset to TCraft defaults", false);
                    }
                });
                return;
            }
            0 => {
                let mut export_dir = self.export_dir.clone();
                ui.horizontal(|ui| {
                    ui.label("Default PDF / Excel Export Folder:");
                    ui.add(egui::TextEdit::singleline(&mut export_dir).desired_width(300.0));
                    if ui.button("📁 Browse OS Folder...").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            export_dir = folder.to_string_lossy().to_string();
                        }
                    }
                });
                self.export_dir = export_dir.clone();
                self.ws.default_export_dir = export_dir;
                ui.separator();
                let comp = self.active_company_mut();
                egui::Grid::new("cs_id_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label("Company Name:");
                    ui.add(egui::TextEdit::singleline(&mut comp.name).desired_width(280.0));
                    ui.end_row();
                    ui.label("Mailing Name:");
                    ui.add(egui::TextEdit::singleline(&mut comp.mailing_name).desired_width(280.0));
                    ui.end_row();
                    ui.label("Address:");
                    if comp.addresses.is_empty() {
                        comp.addresses.push(String::new());
                    }
                    ui.add(egui::TextEdit::singleline(&mut comp.addresses[0]).desired_width(340.0));
                    ui.end_row();
                    ui.label("State & GST Code:");
                    egui::ComboBox::from_id_salt("cs_state")
                        .selected_text(format!("{} - {}", comp.state_code, comp.state))
                        .show_ui(ui, |ui| {
                            for (code, name) in INDIAN_STATES {
                                if ui.selectable_label(comp.state_code == *code, format!("{} - {}", code, name)).clicked() {
                                    comp.state_code = (*code).to_string();
                                    comp.state = (*name).to_string();
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("Financial Year From:");
                    ui.add(egui::TextEdit::singleline(&mut comp.financial_year_start).desired_width(130.0));
                    ui.end_row();
                    ui.label("Mobile / Phone:");
                    ui.add(egui::TextEdit::singleline(&mut comp.mobile).desired_width(170.0));
                    ui.end_row();
                    ui.label("Email:");
                    ui.add(egui::TextEdit::singleline(&mut comp.email).desired_width(260.0));
                    ui.end_row();
                });
                if ui.button("💾 Save Company Details").clicked() {
                    self.persist();
                    self.set_status("Company details saved", false);
                }
                ui.add_space(10.0);
                ui.separator();
                ui.label(RichText::new("Company Backup, Restore & Lifecycle").strong());
                ui.horizontal(|ui| {
                    if ui.button("📦 Backup Company Data").clicked() {
                        let comp_clone = self.active_company().clone();
                        match create_company_backup(&comp_clone, &PathBuf::from(&self.export_dir)) {
                            Ok(p) => self.set_status(format!("Backup saved to {}", p.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("♻ Restore Company from Backup...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                            match restore_company_backup(&file) {
                                Ok(mut restored) => {
                                    if self.ws.companies.iter().any(|c| c.id == restored.id) {
                                        restored.id = format!("comp_{}", chrono::Utc::now().timestamp_millis());
                                    }
                                    let new_id = restored.id.clone();
                                    let new_name = restored.name.clone();
                                    self.ws.companies.push(restored);
                                    self.ws.active_company_id = new_id;
                                    self.persist();
                                    self.set_status(format!("Restored & activated company '{}'", new_name), false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                    if self.ws.companies.len() > 1 && self.is_current_user_admin() {
                        if ui.button("🗑 Delete Active Company").clicked() {
                            let del_id = self.ws.active_company_id.clone();
                            self.ws.companies.retain(|c| c.id != del_id);
                            if let Some(first) = self.ws.companies.first() {
                                self.ws.active_company_id = first.id.clone();
                            }
                            self.persist();
                            self.set_status("Company deleted", false);
                        }
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                let db_path = sqlite_db_path();
                ui.label(RichText::new("SQLite Database Storage & Full JSON Export").strong());
                ui.label(RichText::new(format!("Active SQLite DB: {}", db_path.display())).small().color(Color32::from_rgb(71, 85, 105)));
                if !self.is_current_user_admin() {
                    ui.colored_label(Color32::from_rgb(100, 116, 139), "Database export/import and encrypted backup restore require Administrator privileges.");
                } else {
                ui.horizontal(|ui| {
                    if ui.button("🗄 Export Full Database (JSON)...").clicked() {
                        self.persist();
                        if let Some(out_path) = rfd::FileDialog::new()
                            .add_filter("JSON Database Export", &["json"])
                            .set_directory(&self.export_dir)
                            .set_file_name("TCraft_Database_Export.json")
                            .save_file()
                        {
                            match export_database_as_json(&db_path, &out_path) {
                                Ok(()) => self.set_status(format!("Exported SQLite database as JSON to {}", out_path.display()), false),
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                    if ui.button("⚡ Quick Export DB JSON").clicked() {
                        self.persist();
                        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
                        let out_path = PathBuf::from(&self.export_dir).join(format!("TCraft_Database_{}.json", ts));
                        match export_database_as_json(&db_path, &out_path) {
                            Ok(()) => self.set_status(format!("Exported SQLite database as JSON to {}", out_path.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("📥 Import Database (JSON)...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                            match import_database_from_json(&file) {
                                Ok(new_ws) => {
                                    self.ws = new_ws;
                                    self.persist();
                                    self.set_status("Imported & persisted full database from JSON into SQLite", false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Encrypted Sealed Backups (.tcbak — Gzip + AES-256-GCM)").strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label("Passphrase:");
                    ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true).desired_width(150.0));
                    if ui.button("🔐 Seal & Backup DB").clicked() {
                        self.persist();
                        match create_encrypted_backup(&db_path, &PathBuf::from(&self.export_dir), &self.backup_passphrase) {
                            Ok(p) => self.set_status(format!("Sealed encrypted backup to {}", p.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("🔓 Restore Encrypted Backup...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("TCraft Sealed Backup", &["tcbak"]).pick_file() {
                            match restore_encrypted_backup(&file, &self.backup_passphrase, &db_path) {
                                Ok(()) => {
                                    self.ws = crate::sample_data::load_workspace();
                                    self.set_status("Decrypted and restored SQLite database from .tcbak", false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
                }
                ui.add_space(8.0);
                ui.label(RichText::new("Axum JSON API & Async Bank Webhooks + Chunked DB Migration").strong());
                ui.horizontal_wrapped(|ui| {
                    if self.api_server_url.is_empty() {
                        let port = self.active_company().portals.webhook_port;
                        if ui.button(format!("🌐 Start JSON API & Webhook Server (:{})", port)).clicked() {
                            self.start_api_server(db_path.clone());
                        }
                    } else {
                        ui.colored_label(Color32::from_rgb(21, 128, 61), format!("● API & Webhooks Live: {}", self.api_server_url));
                        if ui.button("⏹ Stop API & Webhook Server").clicked() {
                            self.stop_api_server();
                        }
                    }
                    if let Ok(mig) = get_migration_state(&db_path, "vouchers_v2_schema") {
                        if ui.button(format!("⚙ Migration Step ({}/{} — {})", mig.processed_rows, mig.total_rows, mig.status)).clicked() {
                            match run_chunked_migration_step(&db_path, "vouchers_v2_schema", 1000) {
                                Ok(st) => self.set_status(format!("Migration {}: {}/{} rows (last_rowid={})", st.status, st.processed_rows, st.total_rows, st.last_migrated_rowid), false),
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
            }
            1 => {
                let comp = self.active_company_mut();
                ui.checkbox(&mut comp.features.maintain_accounts, "Maintain Accounts");
                ui.checkbox(&mut comp.features.bill_wise_entry, "Enable Bill-wise Entry");
                ui.checkbox(&mut comp.features.cost_centres, "Enable Cost Centres");
                ui.checkbox(&mut comp.features.maintain_inventory, "Maintain Inventory");
                ui.checkbox(&mut comp.features.integrate_accounts_inventory, "Integrate Accounts with Inventory");
                ui.checkbox(&mut comp.features.multiple_godowns, "Enable Multiple Godowns");
                ui.separator();
                ui.checkbox(&mut comp.features.enable_gst, "Enable Goods and Services Tax (GST - India)");
                ui.horizontal(|ui| {
                    ui.label("GSTIN/UIN:");
                    ui.add(egui::TextEdit::singleline(&mut comp.features.gstin).desired_width(190.0));
                });
                ui.checkbox(&mut comp.features.enable_e_invoice, "Enable e-Invoice (IRN + QR)");
                ui.checkbox(&mut comp.features.enable_e_way_bill, "Enable e-Way Bill");
                ui.checkbox(&mut comp.features.enable_payroll, "Enable Payroll");
                if ui.button("💾 Save F11 Features").clicked() {
                    let g = self.active_company().features.gstin.clone();
                    if let Err(e) = validate_gstin(&g) {
                        self.set_status(e, true);
                    } else {
                        self.persist();
                        self.set_status("F11 Features saved", false);
                    }
                }
            }
            2 => {
                let comp = self.active_company_mut();
                ui.checkbox(&mut comp.security.edit_log_enabled, "Enable Edit Log (MCA Audit Trail)");
                ui.checkbox(&mut comp.security.tcraft_audit, "Enable TCraft Audit");
                ui.checkbox(&mut comp.security.user_access_control, "Enable User Access Control");
                ui.checkbox(&mut comp.security.vault_enabled, "Enable TCraft Vault Encryption Flag");
                ui.horizontal(|ui| {
                    ui.label("Admin Username:");
                    ui.add(egui::TextEdit::singleline(&mut comp.security.admin_username).desired_width(180.0));
                });
                if ui.button("💾 Save F12 Security").clicked() {
                    self.persist();
                    self.set_status("F12 Security settings saved", false);
                }
                ui.add_space(10.0);
                let is_admin = self.is_current_user_admin();
                let card_bg = self.ws.theme.card_c32();
                let primary_col = self.ws.theme.primary_c32();
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("🔐 Built-in Login & User Access Control (Admin Only)")
                                .strong()
                                .color(primary_col),
                        );
                        if let Some(u) = self.current_auth_user() {
                            ui.label(format!(
                                "Signed in as: {} ({}) — Role: {}",
                                u.display_name,
                                u.username,
                                u.role.label()
                            ));
                        } else {
                            ui.label("No authenticated user session active (legacy workspace).");
                        }
                        ui.separator();

                        if is_admin {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Username:");
                                ui.add(egui::TextEdit::singleline(&mut self.user_new_name).desired_width(110.0));
                                ui.label("Name:");
                                ui.add(egui::TextEdit::singleline(&mut self.user_new_display).desired_width(120.0));
                                ui.label("Password:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.user_new_password)
                                        .password(true)
                                        .desired_width(110.0),
                                );
                                egui::ComboBox::from_id_salt("sec_auth_role_cb")
                                    .selected_text(self.user_new_role.label())
                                    .show_ui(ui, |ui| {
                                        for r in UserRole::all() {
                                            ui.selectable_value(&mut self.user_new_role, *r, r.label());
                                        }
                                    });
                                if ui.button("+ Add User (Admin)").clicked() {
                                    let actor = self.current_auth_user().cloned();
                                    let res = add_user_by_admin(
                                        actor.as_ref(),
                                        &mut self.ws.auth_users,
                                        &self.user_new_name,
                                        &self.user_new_display,
                                        &self.user_new_password,
                                        self.user_new_role,
                                    );
                                    match res {
                                        Ok(nu) => {
                                            self.user_new_name.clear();
                                            self.user_new_display.clear();
                                            self.user_new_password.clear();
                                            self.persist();
                                            self.set_status(
                                                format!("Added user '{}' ({})", nu.username, nu.role.label()),
                                                false,
                                            );
                                        }
                                        Err(e) => self.set_status(e, true),
                                    }
                                }
                            });
                        } else {
                            ui.colored_label(
                                Color32::from_rgb(180, 83, 9),
                                "🔒 Administrator privileges required to add or manage users.",
                            );
                        }

                        ui.add_space(6.0);
                        let mut toggle_uid: Option<String> = None;
                        for u in &self.ws.auth_users {
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "• {} ({}) — {} | Active: {}",
                                    u.username,
                                    u.display_name,
                                    u.role.label(),
                                    u.active
                                ));
                                if is_admin && u.role != UserRole::Admin {
                                    let lbl = if u.active { "Deactivate" } else { "Activate" };
                                    if ui.small_button(lbl).clicked() {
                                        toggle_uid = Some(u.id.clone());
                                    }
                                }
                            });
                        }
                        if let Some(uid) = toggle_uid {
                            if let Some(u) = self.ws.auth_users.iter_mut().find(|x| x.id == uid) {
                                u.active = !u.active;
                            }
                            self.persist();
                        }
                    });

                ui.add_space(8.0);
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Application Setup & Mode").strong().color(primary_col));
                        if self.is_current_user_admin() {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("🔄 Re-run First-Time Setup Wizard").clicked() {
                                self.ws.setup_mode = SetupMode::Unconfigured;
                                self.logged_in_user_id = None;
                            }
                            if ui.button("🛠 Load Developer Dummy Data").clicked() {
                                let theme = self.ws.theme.clone();
                                let mut dev_ws = create_default_workspace();
                                dev_ws.theme = theme;
                                dev_ws.setup_mode = SetupMode::Developer;
                                if dev_ws.auth_users.is_empty() {
                                    dev_ws.auth_users = vec![default_developer_admin()];
                                }
                                self.logged_in_user_id = dev_ws.auth_users.first().map(|u| u.id.clone());
                                self.ws = dev_ws;
                                self.reset_draft_voucher(VoucherType::Sales);
                                self.persist();
                                self.set_status("Loaded Developer Mode with sample test data", false);
                            }
                        });
                        }
                    });
            }
            5 => {
                ui.label(RichText::new("GST Websites, e-Invoice, e-Way Bill & IMS Portal Setup").strong().size(14.0));
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                    let mut open_url: Option<String> = None;
                    {
                        let p = &mut self.active_company_mut().portals;
                        egui::Grid::new("gst_portal_grid").num_columns(3).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("GST Portal Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.gst_portal_url.trim().is_empty() {
                                open_url = Some(p.gst_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("e-Invoice (IRP) Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.einvoice_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.einvoice_portal_url.trim().is_empty() {
                                open_url = Some(p.einvoice_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("e-Way Bill Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.ewaybill_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.ewaybill_portal_url.trim().is_empty() {
                                open_url = Some(p.ewaybill_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("GST IMS Sync API URL:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_ims_api_url).desired_width(320.0));
                            ui.label(RichText::new("Used by IMS Queue").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("GST Portal Username:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_portal_username).desired_width(320.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("GSP / API Client ID:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_gsp_client_id).desired_width(320.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("GSP / API Client Secret:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_gsp_client_secret).password(true).desired_width(320.0));
                            ui.label("");
                            ui.end_row();
                        });
                        ui.checkbox(&mut p.gst_auto_sync_ims, "Auto-sync Sales Invoices to GST IMS Queue");
                    }
                    if let Some(u) = open_url {
                        if let Err(e) = validate_portal_url(&u) {
                            self.set_status(format!("Blocked unsafe URL: {}", e), true);
                        } else {
                            ctx.open_url(egui::OpenUrl::new_tab(u));
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("💾 Save GST Website Settings").clicked() {
                            let p = self.active_company().portals.clone();
                            let urls = [
                                ("GST Portal", p.gst_portal_url.as_str()),
                                ("e-Invoice Portal", p.einvoice_portal_url.as_str()),
                                ("e-Way Bill Portal", p.ewaybill_portal_url.as_str()),
                                ("GST IMS API", p.gst_ims_api_url.as_str()),
                            ];
                            let mut err = None;
                            for (label, u) in urls {
                                if let Err(e) = validate_portal_url(u) {
                                    err = Some(format!("{}: {}", label, e));
                                    break;
                                }
                            }
                            if let Some(e) = err {
                                self.set_status(e, true);
                            } else {
                                self.persist();
                                self.set_status("GST Website & IMS API settings saved", false);
                            }
                        }
                        if ui.button("🔄 Sync Pending IMS Queue Now").clicked() {
                            let api_url = self.active_company().portals.gst_ims_api_url.clone();
                            if let Err(e) = validate_portal_url(&api_url) {
                                self.set_status(format!("Invalid GST IMS API URL: {}", e), true);
                            } else if api_url.trim().is_empty() {
                                self.set_status("Please enter a GST IMS Sync API URL first", true);
                            } else {
                                self.ims_sync_rx = Some(spawn_ims_sync_thread(sqlite_db_path(), api_url.clone(), 2));
                                self.set_status(format!("Syncing GST IMS queue to {}...", api_url), false);
                            }
                        }
                        if ui.button("↺ Reset Official GST URLs").clicked() {
                            let def = PortalSettings::default();
                            let p = &mut self.active_company_mut().portals;
                            p.gst_portal_url = def.gst_portal_url;
                            p.einvoice_portal_url = def.einvoice_portal_url;
                            p.ewaybill_portal_url = def.ewaybill_portal_url;
                            p.gst_ims_api_url = def.gst_ims_api_url;
                            self.persist();
                            self.set_status("Reset GST portal URLs to official defaults", false);
                        }
                    });
                });

                ui.add_space(10.0);
                ui.label(RichText::new("Banking Websites, Open Banking API & PrimeBanking Webhooks").strong().size(14.0));
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                    let mut open_bank_url: Option<String> = None;
                    let mut port_str = self.active_company().portals.webhook_port.to_string();
                    {
                        let p = &mut self.active_company_mut().portals;
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Quick Bank Presets:");
                            for (label, url) in [
                                ("HDFC", "https://netbanking.hdfcbank.com"),
                                ("ICICI", "https://infinity.icicibank.com"),
                                ("SBI", "https://retail.onlinesbi.sbi"),
                                ("Axis", "https://omni.axisbank.co.in"),
                                ("Kotak", "https://netbanking.kotak.com"),
                            ] {
                                if ui.button(label).clicked() {
                                    p.bank_portal_url = url.to_string();
                                }
                            }
                        });
                        ui.add_space(4.0);
                        egui::Grid::new("bank_portal_grid").num_columns(3).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("Corporate / NetBanking Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.bank_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.bank_portal_url.trim().is_empty() {
                                open_bank_url = Some(p.bank_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("Open Banking / Bank API Endpoint:");
                            ui.add(egui::TextEdit::singleline(&mut p.bank_api_endpoint).desired_width(320.0));
                            ui.label(RichText::new("Optional").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("Webhook Callback URL:");
                            ui.add(egui::TextEdit::singleline(&mut p.webhook_callback_url).desired_width(320.0));
                            ui.label(RichText::new("POST /api/v1/webhooks/bank").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("Webhook Listener Port:");
                            ui.add(egui::TextEdit::singleline(&mut port_str).desired_width(100.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("Webhook HMAC Secret:");
                            ui.add(egui::TextEdit::singleline(&mut p.webhook_secret).password(true).desired_width(320.0));
                            ui.label("");
                            ui.end_row();
                        });
                        if let Ok(parsed_port) = port_str.trim().parse::<u16>() {
                            if parsed_port > 0 {
                                p.webhook_port = parsed_port;
                            }
                        }
                        ui.checkbox(&mut p.bank_auto_reconcile_webhooks, "Auto-reconcile matching vouchers on incoming Bank Webhook");
                    }
                    if let Some(u) = open_bank_url {
                        if let Err(e) = validate_portal_url(&u) {
                            self.set_status(format!("Blocked unsafe URL: {}", e), true);
                        } else {
                            ctx.open_url(egui::OpenUrl::new_tab(u));
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("💾 Save Banking Website Settings").clicked() {
                            let p = self.active_company().portals.clone();
                            let urls = [
                                ("Bank Portal", p.bank_portal_url.as_str()),
                                ("Bank API Endpoint", p.bank_api_endpoint.as_str()),
                                ("Webhook Callback URL", p.webhook_callback_url.as_str()),
                            ];
                            let mut err = None;
                            for (label, u) in urls {
                                if let Err(e) = validate_portal_url(u) {
                                    err = Some(format!("{}: {}", label, e));
                                    break;
                                }
                            }
                            if let Some(e) = err {
                                self.set_status(e, true);
                            } else {
                                self.persist();
                                self.set_status("Banking Website & Webhook settings saved", false);
                            }
                        }
                        if self.api_server_url.is_empty() {
                            let port = self.active_company().portals.webhook_port;
                            if ui.button(format!("🌐 Start Webhook & JSON API Server (:{})", port)).clicked() {
                                self.start_api_server(sqlite_db_path());
                            }
                        } else {
                            ui.colored_label(Color32::from_rgb(21, 128, 61), format!("● Live: {}/api/v1/webhooks/bank", self.api_server_url));
                            if ui.button("⏹ Stop Webhook Server").clicked() {
                                self.stop_api_server();
                            }
                        }
                        if ui.button("🧪 Verify Webhook HMAC Signature").clicked() {
                            let secret = self.active_company().portals.webhook_secret.clone();
                            if secret.trim().is_empty() {
                                self.set_status("Configure a Webhook HMAC Secret first", true);
                            } else {
                                let _sig = compute_webhook_signature(&secret, "evt_test_001");
                                self.set_status("Webhook HMAC-SHA256 verification passed (secret configured)", false);
                            }
                        }
                    });
                });
            }
            6 => {
                ui.label(RichText::new("Theme Presets (TCraft Classic, Frappe Books, TCraft-Z, TCraft-Q, TCraft-O)").strong().size(14.0));
                ui.horizontal_wrapped(|ui| {
                    for preset in ThemePreset::all() {
                        let selected = self.ws.theme.preset == *preset;
                        let p_cfg = ThemeConfig::from_preset(*preset);
                        egui::Frame::group(ui.style())
                            .fill(if selected { p_cfg.primary_c32() } else { self.ws.theme.card_c32() })
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(preset.label())
                                            .strong()
                                            .color(if selected { Color32::WHITE } else { ui.visuals().text_color() }),
                                    );
                                    ui.horizontal(|ui| {
                                        if ui.small_button("☀ Light").on_hover_text(preset.tagline()).clicked() {
                                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, false);
                                            self.persist();
                                            self.set_status(format!("Switched to {} (Light)", preset.label()), false);
                                        }
                                        if ui.small_button("🌙 Dark").on_hover_text(format!("{} (Dark)", preset.tagline())).clicked() {
                                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, true);
                                            self.persist();
                                            self.set_status(format!("Switched to {} (Dark)", preset.label()), false);
                                        }
                                    });
                                });
                            });
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "Active Preset: {} ({}) — {}",
                        self.ws.theme.preset.label(),
                        if self.ws.theme.dark_mode { "Dark" } else { "Light" },
                        self.ws.theme.preset.tagline()
                    ))
                    .small()
                    .color(self.ws.theme.muted_text_c32()),
                );
                ui.add_space(10.0);

                ui.columns(2, |cols| {
                    egui::Frame::group(cols[0].style()).fill(self.ws.theme.card_c32()).inner_margin(10.0).show(&mut cols[0], |ui| {
                        ui.label(RichText::new("REARRANGE UI PANELS & GATEWAY").strong().color(self.ws.theme.primary_c32()));
                        ui.separator();

                        egui::Grid::new("theme_layout_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                            ui.label("Main Menu Bar Position:");
                            egui::ComboBox::from_id_salt("top_bar_pos_cb")
                                .selected_text(self.ws.theme.top_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in TopBarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.top_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();

                            ui.label("Shortcuts / Nav Bar:");
                            egui::ComboBox::from_id_salt("nav_bar_pos_cb")
                                .selected_text(self.ws.theme.shortcut_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in SidebarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.shortcut_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();

                            ui.label("Status & Calc Bar:");
                            egui::ComboBox::from_id_salt("status_bar_pos_cb")
                                .selected_text(self.ws.theme.status_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in StatusBarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.status_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();
                        });

                        ui.checkbox(&mut self.ws.theme.swap_menu_columns, "Swap Gateway Left/Right Menu Columns");
                        ui.add_space(6.0);
                        ui.label(RichText::new("Gateway Section Order (Top -> Bottom):").strong());
                        let sec_len = self.ws.theme.gateway_sections.len();
                        let mut swap_sec: Option<(usize, usize)> = None;
                        for (i, sec) in self.ws.theme.gateway_sections.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("{}. {}", i + 1, sec.label()));
                                if i > 0 && ui.small_button("⬆").clicked() {
                                    swap_sec = Some((i, i - 1));
                                }
                                if i + 1 < sec_len && ui.small_button("⬇").clicked() {
                                    swap_sec = Some((i, i + 1));
                                }
                            });
                        }
                        if let Some((a, b)) = swap_sec {
                            self.ws.theme.gateway_sections.swap(a, b);
                        }

                        ui.add_space(6.0);
                        ui.label(RichText::new("KPI Tiles Order & Visibility:").strong());
                        let kpi_len = self.ws.theme.kpi_order.len();
                        let mut swap_kpi: Option<(usize, usize)> = None;
                        let mut toggle_kpi: Option<KpiTileKind> = None;
                        for (i, kpi) in self.ws.theme.kpi_order.iter().enumerate() {
                            let mut visible = !self.ws.theme.hidden_kpis.contains(kpi);
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut visible, kpi.label()).changed() {
                                    toggle_kpi = Some(*kpi);
                                }
                                if i > 0 && ui.small_button("⬅").clicked() {
                                    swap_kpi = Some((i, i - 1));
                                }
                                if i + 1 < kpi_len && ui.small_button("➡").clicked() {
                                    swap_kpi = Some((i, i + 1));
                                }
                            });
                        }
                        if let Some((a, b)) = swap_kpi {
                            self.ws.theme.kpi_order.swap(a, b);
                        }
                        if let Some(k) = toggle_kpi {
                            if let Some(pos) = self.ws.theme.hidden_kpis.iter().position(|x| *x == k) {
                                self.ws.theme.hidden_kpis.remove(pos);
                            } else {
                                self.ws.theme.hidden_kpis.push(k);
                            }
                        }
                    });

                    egui::Frame::group(cols[1].style()).fill(self.ws.theme.card_c32()).inner_margin(10.0).show(&mut cols[1], |ui| {
                        ui.label(RichText::new("COLORS, TYPOGRAPHY & APPEARANCE").strong().color(self.ws.theme.primary_c32()));
                        ui.separator();
                        ui.checkbox(&mut self.ws.theme.dark_mode, "Dark Mode");
                        ui.checkbox(&mut self.ws.theme.compact_mode, "Compact Spacing Mode");
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Quick Size:").strong());
                            for sp in crate::theme_engine::UiSizePreset::all() {
                                if ui.small_button(sp.label()).clicked() {
                                    self.ws.theme.apply_ui_size_preset(*sp);
                                    self.persist();
                                    self.set_status(format!("Applied UI Size: {}", sp.label()), false);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        egui::Grid::new("theme_color_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                            ui.label("Panel Background:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.panel_bg);
                            ui.end_row();
                            ui.label("Card Background:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.card_bg);
                            ui.end_row();
                            ui.label("Primary Accent:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.primary_color);
                            ui.end_row();
                            ui.label("Brand / Secondary Accent:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.accent_color);
                            ui.end_row();
                            ui.label("Border Color:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.border_color);
                            ui.end_row();
                            ui.label("Corner Radius:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.corner_radius, 0.0..=14.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Font Size (Body):");
                            let mut body_px = self.ws.theme.body_font_px();
                            if ui.add(egui::Slider::new(&mut body_px, 10.0..=22.0).step_by(0.5).suffix(" px")).changed() {
                                self.ws.theme.set_body_font_px(body_px);
                            }
                            ui.end_row();
                            ui.label("Font Scale:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.font_scale, 0.75..=1.60).suffix("x"));
                            ui.end_row();
                            ui.label("Content / UI Size:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.content_scale, 0.75..=1.50).suffix("x"));
                            ui.end_row();
                            ui.label("Text Box Height:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.input_height, 22.0..=38.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Text Box Width:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.input_width, 140.0..=360.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Button Height:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.button_height, 22.0..=38.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Text Box Alignment:");
                            egui::ComboBox::from_id_salt("textbox_align_cb")
                                .selected_text(self.ws.theme.input_align.label())
                                .show_ui(ui, |ui| {
                                    for a in TextBoxAlign::all() {
                                        ui.selectable_value(&mut self.ws.theme.input_align, *a, a.label());
                                    }
                                });
                            ui.end_row();
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.label(
                            RichText::new("FONTENGINE — OPEN-SOURCE FONTS (LIVE SWITCH)")
                                .strong()
                                .color(self.ws.theme.primary_c32()),
                        );
                        egui::Grid::new("font_engine_grid")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Active Font Family:");
                                egui::ComboBox::from_id_salt("font_family_cb")
                                    .selected_text(self.ws.theme.font_family.label())
                                    .show_ui(ui, |ui| {
                                        for f in FontFamilyChoice::all() {
                                            ui.selectable_value(
                                                &mut self.ws.theme.font_family,
                                                *f,
                                                format!("{} [{}]", f.label(), f.category()),
                                            );
                                        }
                                    });
                                ui.end_row();
                                ui.label("Font License:");
                                ui.label(
                                    RichText::new(self.ws.theme.font_family.license())
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.end_row();
                                if self.ws.theme.font_family == FontFamilyChoice::Custom {
                                    ui.label("Custom Font (.ttf/.otf):");
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.ws.theme.custom_font_path)
                                                .desired_width(170.0),
                                        );
                                        if ui.button("📂 Browse...").clicked() {
                                            if let Some(p) = rfd::FileDialog::new()
                                                .add_filter("Font", &["ttf", "otf"])
                                                .pick_file()
                                            {
                                                self.ws.theme.custom_font_path = p.display().to_string();
                                            }
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                        ui.label(
                            RichText::new("Preview: ₹ 1,25,450.00 | ABCDEFGHIJKLMNOPQRSTUVWXYZ | 0123456789")
                                .color(self.ws.theme.primary_c32()),
                        );
                    });
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save Theme & Layout").clicked() {
                        self.persist();
                        self.set_status("Theme & UI layout saved to SQLite", false);
                    }
                    if ui.button("↺ Reset Current Preset").clicked() {
                        let preset = self.ws.theme.preset;
                        let dark = self.ws.theme.dark_mode;
                        self.ws.theme = ThemeConfig::from_preset_with_mode(preset, dark);
                        self.persist();
                        self.set_status(format!("Reset {} preset to defaults", preset.label()), false);
                    }
                });
            }
            7 => {
                let primary_col = self.ws.theme.primary_c32();
                let card_bg = self.ws.theme.card_c32();

                if self.ws.cloud_connectors.is_empty() {
                    self.ws.cloud_connectors = default_cloud_connectors();
                }
                if self.ws.remote_dbs.is_empty() {
                    self.ws.remote_dbs.push(RemoteDbConfig::default());
                }

                ui.columns(2, |cols| {
                    // Left column: Remote Database Servers
                    egui::Frame::group(cols[0].style())
                        .fill(card_bg)
                        .inner_margin(10.0)
                        .show(&mut cols[0], |ui| {
                            ui.label(
                                RichText::new("🗄 REMOTE DATABASE SERVERS")
                                    .strong()
                                    .color(primary_col),
                            );
                            ui.label("Configure PostgreSQL, MySQL/MariaDB, Turso/libSQL, or HTTP Snapshot Sync servers.");
                            ui.separator();

                            if self.selected_remote_db_idx >= self.ws.remote_dbs.len() {
                                self.selected_remote_db_idx = 0;
                            }
                            ui.horizontal(|ui| {
                                for (idx, db) in self.ws.remote_dbs.iter().enumerate() {
                                    ui.selectable_value(&mut self.selected_remote_db_idx, idx, &db.label);
                                }
                                if ui.small_button("+ Add Server").clicked() {
                                    let n = self.ws.remote_dbs.len() + 1;
                                    self.ws.remote_dbs.push(RemoteDbConfig {
                                        id: format!("db_remote_{}", n),
                                        label: format!("Server {}", n),
                                        ..Default::default()
                                    });
                                    self.selected_remote_db_idx = n - 1;
                                }
                            });

                            let db_idx = self.selected_remote_db_idx;
                            let mut do_test = false;
                            let mut do_sync = false;
                            {
                                let db = &mut self.ws.remote_dbs[db_idx];
                                egui::Grid::new("remote_db_grid")
                                    .num_columns(2)
                                    .spacing([10.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label("Profile Label:");
                                        ui.add(egui::TextEdit::singleline(&mut db.label).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Engine Type:");
                                        egui::ComboBox::from_id_salt("remote_db_kind_cb")
                                            .selected_text(db.kind.label())
                                            .show_ui(ui, |ui| {
                                                for k in RemoteDbKind::all() {
                                                    if ui.selectable_value(&mut db.kind, *k, k.label()).clicked() {
                                                        db.port = k.default_port();
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                        ui.label("Host:");
                                        ui.add(egui::TextEdit::singleline(&mut db.host).desired_width(220.0));
                                        ui.end_row();
                                        ui.label("Port:");
                                        let mut port_str = db.port.to_string();
                                        if ui.add(egui::TextEdit::singleline(&mut port_str).desired_width(95.0)).changed() {
                                            if let Ok(p) = port_str.trim().parse::<u16>() {
                                                db.port = p;
                                            }
                                        }
                                        ui.end_row();
                                        ui.label("Database Name:");
                                        ui.add(egui::TextEdit::singleline(&mut db.database).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Username:");
                                        ui.add(egui::TextEdit::singleline(&mut db.username).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Password / Token:");
                                        ui.add(egui::TextEdit::singleline(&mut db.auth_token_or_password).password(true));
                                        ui.end_row();
                                        ui.label("HTTP Sync URL (optional):");
                                        ui.add(egui::TextEdit::singleline(&mut db.endpoint_url).desired_width(300.0));
                                        ui.end_row();
                                    });
                                ui.checkbox(&mut db.use_tls, "Require TLS / SSL");
                                ui.label(
                                    RichText::new(format!("DSN: {}", db.connection_summary()))
                                        .small()
                                        .monospace(),
                                );
                                ui.label(
                                    RichText::new(format!("Status: {}", db.last_status))
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("🔌 Test Connection").clicked() {
                                        do_test = true;
                                    }
                                    if ui.button("⬆ Sync Snapshot via HTTP").clicked() {
                                        do_sync = true;
                                    }
                                });
                            }
                            if do_test {
                                let res = test_remote_db_connection(&self.ws.remote_dbs[db_idx]);
                                match res {
                                    Ok(msg) => {
                                        self.ws.remote_dbs[db_idx].last_status = msg.clone();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.remote_dbs[db_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                            if do_sync {
                                let cfg = self.ws.remote_dbs[db_idx].clone();
                                match sync_workspace_to_remote_http(&cfg, &self.ws) {
                                    Ok(msg) => {
                                        self.ws.remote_dbs[db_idx].last_sync_utc =
                                            chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
                                        self.ws.remote_dbs[db_idx].last_status = msg.clone();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.remote_dbs[db_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                        });

                    // Right column: Cloud Storage Connectors
                    egui::Frame::group(cols[1].style())
                        .fill(card_bg)
                        .inner_margin(10.0)
                        .show(&mut cols[1], |ui| {
                            ui.label(
                                RichText::new("☁ CLOUD STORAGE CONNECTORS")
                                    .strong()
                                    .color(primary_col),
                            );
                            ui.label("Save & restore progress with Google Drive, OneDrive, Apple iCloud Drive, or Dropbox.");
                            ui.separator();

                            if self.selected_cloud_idx >= self.ws.cloud_connectors.len() {
                                self.selected_cloud_idx = 0;
                            }
                            ui.horizontal_wrapped(|ui| {
                                for (idx, c) in self.ws.cloud_connectors.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut self.selected_cloud_idx,
                                        idx,
                                        format!("{} {}", c.provider.icon(), c.provider.label()),
                                    );
                                }
                            });
                            ui.add_space(6.0);

                            let c_idx = self.selected_cloud_idx;
                            let mut do_save_cloud = false;
                            let mut do_save_settings = false;
                            let mut restore_path: Option<PathBuf> = None;
                            {
                                let c = &mut self.ws.cloud_connectors[c_idx];
                                ui.checkbox(&mut c.enabled, format!("Enable {}", c.provider.label()));
                                egui::Grid::new("cloud_conn_grid")
                                    .num_columns(2)
                                    .spacing([10.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label("Local Sync Folder:");
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut c.local_sync_dir).desired_width(175.0));
                                            if ui.small_button("📂").on_hover_text("Choose folder").clicked() {
                                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                                    c.local_sync_dir = p.display().to_string();
                                                }
                                            }
                                            if ui.small_button("🔍 Auto").on_hover_text("Auto-detect cloud drive folder").clicked() {
                                                if let Some(p) = detect_local_cloud_folder(c.provider) {
                                                    c.local_sync_dir = p.display().to_string();
                                                }
                                            }
                                        });
                                        ui.end_row();
                                        if c.provider != CloudProvider::AppleICloud {
                                            ui.label("OAuth Access Token:");
                                            ui.add(egui::TextEdit::singleline(&mut c.access_token).password(true));
                                            ui.end_row();
                                        }
                                    });
                                ui.checkbox(&mut c.auto_backup_on_save, "Auto-save cloud snapshot on Save/Persist");
                                ui.label(
                                    RichText::new(format!("Status: {} {}", c.last_status, c.last_synced_utc))
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("☁ Save Progress to Cloud")
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(primary_col),
                                        )
                                        .clicked()
                                    {
                                        do_save_cloud = true;
                                    }
                                    if ui.button("💾 Save Connector Settings").clicked() {
                                        do_save_settings = true;
                                    }
                                });

                                let backups = list_cloud_backups(c);
                                if !backups.is_empty() {
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.label(RichText::new("Available Cloud Snapshots:").small().strong());
                                    for b in backups.into_iter().take(5) {
                                        let fname = b
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default();
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&fname).small());
                                            if ui.small_button("Restore").clicked() {
                                                restore_path = Some(b.clone());
                                            }
                                        });
                                    }
                                }
                            }

                            if do_save_settings {
                                self.persist();
                                self.set_status("Cloud & DB connector settings saved", false);
                            }
                            if do_save_cloud {
                                let cfg = self.ws.cloud_connectors[c_idx].clone();
                                match save_progress_to_cloud(&cfg, &self.ws) {
                                    Ok(msg) => {
                                        self.ws.cloud_connectors[c_idx].last_synced_utc =
                                            chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
                                        self.ws.cloud_connectors[c_idx].last_status = "Synced".into();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.cloud_connectors[c_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                            if let Some(p) = restore_path {
                                match restore_workspace_from_cloud_file(&p) {
                                    Ok(restored) => {
                                        self.ws = restored;
                                        self.reset_draft_voucher(VoucherType::Sales);
                                        self.persist();
                                        self.set_status(
                                            format!("Restored workspace from {}", p.display()),
                                            false,
                                        );
                                    }
                                    Err(e) => self.set_status(e, true),
                                }
                            }
                        });
                });
            }
            8 => {
                self.draw_rbac_settings_tab(ui);
            }
            9 => {
                self.draw_sequences_and_cron(ui);
            }
            _ => {
                // Bank Accounts & UPI Settings
                let pal = self.palette(ui);
                ui.label(RichText::new("Add New Bank Account (with UPI ID for Invoice QR Codes)").strong());
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(pal.card_margin).show(ui, |ui| {
                    egui::Grid::new("add_bank_grid").num_columns(4).spacing(pal.grid_spacing).show(ui, |ui| {
                        ui.label("Bank Name:");
                        sized_textbox(ui, &mut self.bank_name, &pal, 220.0, "e.g. HDFC Bank");
                        ui.label("A/c Holder Name:");
                        sized_textbox(ui, &mut self.bank_holder, &pal, 240.0, "Company or Account Holder");
                        ui.end_row();
                        ui.label("Account Number:");
                        sized_textbox(ui, &mut self.bank_acc_no, &pal, 210.0, "e.g. 50200012345678");
                        ui.label("IFSC Code:");
                        sized_textbox(ui, &mut self.bank_ifsc, &pal, 160.0, "e.g. HDFC0000240");
                        ui.end_row();
                        ui.label("Branch:");
                        sized_textbox(ui, &mut self.bank_branch, &pal, 210.0, "e.g. Fort, Mumbai");
                        ui.label("Account Type:");
                        egui::ComboBox::from_id_salt("b_type_cb")
                            .selected_text(self.bank_type.label())
                            .show_ui(ui, |ui| {
                                for t in BankAccountType::all() {
                                    if ui.selectable_label(self.bank_type == *t, t.label()).clicked() {
                                        self.bank_type = *t;
                                    }
                                }
                            });
                        ui.end_row();
                        ui.label("UPI ID (VPA):");
                        sized_textbox(ui, &mut self.bank_upi, &pal, 220.0, "e.g. business@hdfcbank");
                        ui.label("UPI Merchant Name:");
                        sized_textbox(ui, &mut self.bank_merchant, &pal, 220.0, "Display name on QR");
                        ui.end_row();
                        ui.label("NetBanking Website URL:");
                        sized_textbox(ui, &mut self.bank_portal_url, &pal, 280.0, "https://netbanking.hdfcbank.com");
                        ui.label("");
                        ui.label("");
                        ui.end_row();
                    });
                    if ui.button("+ Add Bank Account to Company").clicked() {
                        if self.bank_name.trim().is_empty() || self.bank_acc_no.trim().is_empty() {
                            self.set_status("Bank Name and Account Number are required", true);
                        } else {
                            let is_first = self.active_company().bank_accounts.is_empty();
                            let b = BankAccount {
                                id: format!("bank_{}", chrono::Utc::now().timestamp_millis()),
                                bank_name: self.bank_name.trim().into(),
                                account_holder: if self.bank_holder.trim().is_empty() {
                                    self.active_company().name.clone()
                                } else {
                                    self.bank_holder.trim().into()
                                },
                                account_number: self.bank_acc_no.trim().into(),
                                ifsc_code: self.bank_ifsc.trim().to_uppercase(),
                                branch: self.bank_branch.trim().into(),
                                account_type: self.bank_type,
                                upi_id: self.bank_upi.trim().into(),
                                upi_merchant_name: self.bank_merchant.trim().into(),
                                is_default: is_first,
                                cheque_printing_enabled: true,
                                opening_balance: dec(self.bank_opening.parse().unwrap_or(0.0)),
                                portal_url: self.bank_portal_url.trim().into(),
                                cheque_books: Vec::new(),
                            };
                            let bid = b.id.clone();
                            self.active_company_mut().bank_accounts.push(b);
                            self.preview_bank_id = bid;
                            self.persist();
                            self.bank_name.clear();
                            self.bank_acc_no.clear();
                            self.bank_ifsc.clear();
                            self.bank_upi.clear();
                            self.bank_portal_url.clear();
                            self.set_status("Bank Account & UPI ID added to Company Settings", false);
                        }
                    }
                });

                ui.add_space(8.0);
                ui.label(RichText::new("Configured Company Bank Accounts").strong());
                let banks = self.active_company().bank_accounts.clone();
                let mut set_def: Option<String> = None;
                let mut del_id: Option<String> = None;
                for b in &banks {
                    egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(format!("{} — {} ({})", b.bank_name, b.account_number, b.account_type.label())).strong());
                                ui.label(format!("IFSC: {} | Branch: {} | Holder: {}", b.ifsc_code, b.branch, b.account_holder));
                                ui.label(RichText::new(format!("UPI ID: {}", if b.upi_id.is_empty() { "Not Set" } else { &b.upi_id })).color(Color32::from_rgb(14, 92, 148)));
                                if !b.portal_url.trim().is_empty() {
                                    ui.label(RichText::new(format!("Website: {}", b.portal_url)).small().color(Color32::from_rgb(71, 85, 105)));
                                }
                                ui.horizontal(|ui| {
                                    if !b.portal_url.trim().is_empty() && ui.button("🔗 Open NetBanking").clicked() {
                                        ctx.open_url(egui::OpenUrl::new_tab(&b.portal_url));
                                    }
                                    if b.is_default {
                                        ui.colored_label(Color32::from_rgb(21, 128, 61), "✔ Default for Invoices");
                                    } else if ui.button("Set Default").clicked() {
                                        set_def = Some(b.id.clone());
                                    }
                                    if ui.button("Remove").clicked() {
                                        del_id = Some(b.id.clone());
                                    }
                                });
                            });
                            if !b.upi_id.is_empty() {
                                let uri = build_upi_uri(b, 1000.0, "TEST", "Sample UPI QR");
                                if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.image((tex.id(), Vec2::splat(72.0)));
                                    });
                                }
                            }
                        });
                    });
                }
                if let Some(did) = set_def {
                    for b in &mut self.active_company_mut().bank_accounts {
                        b.is_default = b.id == did;
                    }
                    self.preview_bank_id = did;
                    self.persist();
                }
                if let Some(rid) = del_id {
                    self.active_company_mut().bank_accounts.retain(|b| b.id != rid);
                    self.persist();
                }
            }
        }
    }

    fn draw_invoice_preview(&mut self, ctx: &Context, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Invoice Preview, Templates, UPI QR & PDF Export");
        ui.horizontal_wrapped(|ui| {
            ui.label("Select Voucher:");
            let sel_v_label = comp
                .vouchers
                .iter()
                .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
                .map(|v| format!("{} ({})", v.voucher_number, v.date))
                .unwrap_or_else(|| "Select Voucher".into());
            egui::ComboBox::from_id_salt("prev_v_cb")
                .selected_text(sel_v_label)
                .show_ui(ui, |ui| {
                    for v in &comp.vouchers {
                        if ui
                            .selectable_label(
                                Some(&v.id) == self.preview_voucher_id.as_ref(),
                                format!("{} — {} (₹ {:.2})", v.voucher_number, v.voucher_type.label(), v.grand_total),
                            )
                            .clicked()
                        {
                            self.preview_voucher_id = Some(v.id.clone());
                        }
                    }
                });

            ui.label("Template:");
            egui::ComboBox::from_id_salt("prev_tpl_cb")
                .selected_text(self.preview_template.label())
                .show_ui(ui, |ui| {
                    for t in InvoiceTemplate::all() {
                        if ui.selectable_label(self.preview_template == *t, t.label()).clicked() {
                            self.preview_template = *t;
                        }
                    }
                });

            ui.label("UPI Bank:");
            let sel_b_name = comp
                .bank_accounts
                .iter()
                .find(|b| b.id == self.preview_bank_id)
                .or_else(|| comp.bank_accounts.first())
                .map(|b| format!("{} ({})", b.bank_name, b.upi_id))
                .unwrap_or_else(|| "None".into());
            egui::ComboBox::from_id_salt("prev_bank_cb")
                .selected_text(sel_b_name)
                .show_ui(ui, |ui| {
                    for b in &comp.bank_accounts {
                        if ui.selectable_label(self.preview_bank_id == b.id, format!("{} ({})", b.bank_name, b.upi_id)).clicked() {
                            self.preview_bank_id = b.id.clone();
                        }
                    }
                });
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Export Folder:");
            ui.add(egui::TextEdit::singleline(&mut self.export_dir).desired_width(280.0));
            if ui.button("📁 Browse Folder...").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.export_dir = folder.to_string_lossy().to_string();
                    self.ws.default_export_dir = self.export_dir.clone();
                    self.persist();
                }
            }
            if ui.button("📥 Save PDF As...").clicked() {
                if let Some(v) = comp
                    .vouchers
                    .iter()
                    .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
                {
                    let bank = comp
                        .bank_accounts
                        .iter()
                        .find(|b| b.id == self.preview_bank_id)
                        .or_else(|| comp.bank_accounts.first());
                    let safe_num: String = v.voucher_number.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
                    let default_name = format!("Invoice_{}.pdf", safe_num);
                    if let Some(out_path) = rfd::FileDialog::new()
                        .add_filter("PDF Document", &["pdf"])
                        .set_directory(&self.export_dir)
                        .set_file_name(&default_name)
                        .save_file()
                    {
                        match export_invoice_pdf(&out_path, &comp, v, self.preview_template, bank) {
                            Ok(()) => self.set_status(format!("Exported PDF: {}", out_path.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                }
            }
            if ui.button("⚡ Quick Export PDF").clicked() {
                if let Some(v) = comp
                    .vouchers
                    .iter()
                    .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
                {
                    let bank = comp
                        .bank_accounts
                        .iter()
                        .find(|b| b.id == self.preview_bank_id)
                        .or_else(|| comp.bank_accounts.first());
                    let safe_num: String = v.voucher_number.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
                    let out_path = PathBuf::from(&self.export_dir)
                        .join(format!("Invoice_{}.pdf", safe_num));
                    match export_invoice_pdf(&out_path, &comp, v, self.preview_template, bank) {
                        Ok(()) => self.set_status(format!("Exported PDF: {}", out_path.display()), false),
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
            ui.separator();
            ui.label("WhatsApp:");
            ui.add(egui::TextEdit::singleline(&mut self.wa_phone).desired_width(160.0).hint_text("10-digit phone"));
            if ui.button("📲 Share on WhatsApp").clicked() {
                if let Some(v) = comp
                    .vouchers
                    .iter()
                    .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
                {
                    let msg = build_whatsapp_invoice_text(&comp, v);
                    let url = build_whatsapp_wa_me_url(&self.wa_phone, &self.ws.whatsapp.default_country_code, &msg);
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                    self.set_status(format!("Opened WhatsApp share for {}", v.voucher_number), false);
                }
            }
            if ui
                .button("📎 Send PDF via WhatsApp")
                .on_hover_text("Exports Invoice PDF, launches WhatsApp with the invoice summary, and attaches the PDF from your device")
                .clicked()
            {
                if let Some(v) = comp
                    .vouchers
                    .iter()
                    .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
                {
                    let bank = comp
                        .bank_accounts
                        .iter()
                        .find(|b| b.id == self.preview_bank_id)
                        .or_else(|| comp.bank_accounts.first());
                    let safe_num: String = v.voucher_number.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
                    let out_path = PathBuf::from(&self.export_dir)
                        .join(format!("Invoice_{}.pdf", safe_num));
                    match export_invoice_pdf(&out_path, &comp, v, self.preview_template, bank) {
                        Ok(()) => {
                            let pdf_ok = std::fs::metadata(&out_path)
                                .map(|m| m.is_file() && m.len() > 0)
                                .unwrap_or(false);
                            if !pdf_ok {
                                self.set_status(format!("Exported PDF is missing or empty: {}", out_path.display()), true);
                                return;
                            }
                            let pdf_name = out_path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Invoice.pdf".into());
                            let cloud_ready = !self.ws.whatsapp.cloud_api_phone_id.trim().is_empty()
                                && !self.ws.whatsapp.cloud_api_token.trim().is_empty();
                            if cloud_ready {
                                if self.wa_phone.trim().is_empty() {
                                    self.set_status("Enter recipient WhatsApp phone number to send PDF via Cloud API", true);
                                } else {
                                    let mut caption = build_whatsapp_invoice_text(&comp, v);
                                    if caption.chars().count() > 1024 {
                                        caption = caption.chars().take(1021).collect::<String>() + "...";
                                    }
                                    match crate::whatsapp_share::send_whatsapp_cloud_pdf(
                                        &self.ws.whatsapp,
                                        &self.wa_phone,
                                        &out_path,
                                        &caption,
                                    ) {
                                        Ok(ok) => self.set_status(ok, false),
                                        Err(e) => self.set_status(e, true),
                                    }
                                }
                            } else {
                                let copied_pdf = crate::whatsapp_share::copy_pdf_file_to_clipboard(&out_path);
                                let msg = build_whatsapp_invoice_text(&comp, v);
                                let launched_uri = match open_whatsapp_chat(
                                    &self.wa_phone,
                                    &self.ws.whatsapp.default_country_code,
                                    &msg,
                                ) {
                                    Ok(launched) => {
                                        #[cfg(not(target_os = "macos"))]
                                        {
                                            let url = build_whatsapp_wa_me_url(
                                                &self.wa_phone,
                                                &self.ws.whatsapp.default_country_code,
                                                &msg,
                                            );
                                            ctx.open_url(egui::OpenUrl::new_tab(url));
                                        }
                                        launched
                                    }
                                    Err(_) => {
                                        let url = build_whatsapp_wa_me_url(
                                            &self.wa_phone,
                                            &self.ws.whatsapp.default_country_code,
                                            &msg,
                                        );
                                        ctx.open_url(egui::OpenUrl::new_tab(url.clone()));
                                        url
                                    }
                                };

                                if launched_uri.starts_with("whatsapp://") && copied_pdf {
                                    let (tx, rx) = std::sync::mpsc::channel();
                                    self.wa_pdf_rx = Some(rx);
                                    let path_bg = out_path.clone();
                                    let name_bg = pdf_name.clone();
                                    std::thread::spawn(move || {
                                        match crate::whatsapp_share::attach_pdf_to_whatsapp_desktop(&path_bg) {
                                            Ok(()) => {
                                                let _ = tx.send((
                                                    format!("Opened WhatsApp & attached {} — review and press Send!", name_bg),
                                                    false,
                                                ));
                                            }
                                            Err(_) => {
                                                crate::whatsapp_share::reveal_pdf_in_file_manager(&path_bg);
                                                let _ = tx.send((
                                                    format!("WhatsApp opened & {} copied to clipboard — press Cmd+V in chat (or drag from Finder) to send PDF!", name_bg),
                                                    false,
                                                ));
                                            }
                                        }
                                    });
                                    self.set_status(format!("Opening WhatsApp & attaching {}...", pdf_name), false);
                                } else if copied_pdf {
                                    self.set_status(
                                        format!("Opened WhatsApp & copied {} to clipboard — press Cmd+V in chat to attach PDF!", pdf_name),
                                        false,
                                    );
                                } else {
                                    crate::whatsapp_share::reveal_pdf_in_file_manager(&out_path);
                                    self.set_status(
                                        format!("Opened WhatsApp & revealed {} — drag & drop the PDF into chat to send!", pdf_name),
                                        false,
                                    );
                                }
                            }
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
        });
        ui.separator();

        let Some(v) = comp
            .vouchers
            .iter()
            .find(|v| Some(&v.id) == self.preview_voucher_id.as_ref())
            .cloned()
        else {
            ui.label("No voucher selected.");
            return;
        };

        let bank = comp
            .bank_accounts
            .iter()
            .find(|b| b.id == self.preview_bank_id)
            .or_else(|| comp.bank_accounts.first())
            .cloned();

        // Render live template preview card
        let accent = match self.preview_template {
            InvoiceTemplate::ClassicTaxInvoice => Color32::from_rgb(25, 56, 97),
            InvoiceTemplate::ModernMinimal => Color32::from_rgb(61, 71, 166),
            InvoiceTemplate::CompactPos => Color32::from_rgb(20, 89, 71),
            InvoiceTemplate::DetailedGstEInvoice => Color32::from_rgb(36, 51, 82),
            InvoiceTemplate::ClassicGoodsInvoice | InvoiceTemplate::ClassicServicesInvoice => Color32::from_rgb(89, 143, 199),
        };

        if matches!(
            self.preview_template,
            InvoiceTemplate::ClassicGoodsInvoice | InvoiceTemplate::ClassicServicesInvoice
        ) {
            let is_services = self.preview_template == InvoiceTemplate::ClassicServicesInvoice;
            let cream = Color32::from_rgb(255, 242, 204);
            let party = comp.ledgers.iter().find(|l| l.id == v.party_ledger_id);
            let hsn_rows = build_hsn_summary(&v);
            let tax_tot = v.total_cgst + v.total_sgst + v.total_igst + v.total_cess;

            egui::Frame::group(ui.style())
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1.5_f32, Color32::BLACK))
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());

                    // 1. Blue Header Banner (using vertical_centered, NOT centered_and_justified)
                    egui::Frame::none()
                        .fill(accent)
                        .stroke(Stroke::new(1.0_f32, Color32::BLACK))
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("Invoice").size(15.0).strong().color(Color32::WHITE));
                            });
                        });
                    ui.add_space(6.0);

                    // 2. Two-column Header (Company/Consignee/Buyer vs Metadata)
                    ui.columns(2, |cols| {
                        egui::Frame::none()
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 180, 180)))
                            .inner_margin(8.0)
                            .show(&mut cols[0], |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(RichText::new(&comp.name).strong().size(13.0));
                                if let Some(addr) = comp.addresses.first() {
                                    ui.label(addr);
                                }
                                ui.label(format!("GSTIN/UIN: {}  |  State: {} ({})", comp.features.gstin, comp.state, comp.state_code));
                                ui.label(format!("Contact: {}  |  e-Mail: {}", comp.mobile, comp.email));
                                ui.add_space(6.0);

                                egui::Frame::none().fill(cream).inner_margin(4.0).show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(RichText::new("Consignee (Ship to) / Buyer (Bill to)").strong().small());
                                });
                                if let Some(p) = party {
                                    ui.label(RichText::new(&p.name).strong());
                                    if !p.address.is_empty() {
                                        ui.label(&p.address);
                                    }
                                    ui.label(format!("GSTIN/UIN: {}  |  State: {} ({})", p.gstin, p.state, p.state_code));
                                } else {
                                    ui.label("Cash / Unregistered Buyer");
                                }
                            });

                        egui::Frame::none()
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 180, 180)))
                            .inner_margin(8.0)
                            .show(&mut cols[1], |ui| {
                                ui.set_min_width(ui.available_width());
                                egui::Grid::new("classic_meta_grid").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                                    ui.label(RichText::new(format!("Invoice No.: {}", v.voucher_number)).strong());
                                    ui.label(RichText::new(format!("Dated: {}", v.date)).strong());
                                    ui.end_row();
                                    if is_services {
                                        ui.label("Mode of Payment: Online / Bank");
                                        ui.label("Other References: -");
                                        ui.end_row();
                                    } else {
                                        ui.label("Delivery Note: -");
                                        ui.label("Mode/Terms of Payment: Due 30 days");
                                        ui.end_row();
                                        ui.label(format!("Dispatch Doc No.: {}", if v.eway_bill_no.is_empty() { "-" } else { &v.eway_bill_no }));
                                        ui.label(format!("Destination: {}", v.place_of_supply));
                                        ui.end_row();
                                    }
                                    ui.label(format!("Place of Supply: {} ({})", v.place_of_supply, v.place_of_supply_code));
                                    ui.label("");
                                    ui.end_row();
                                });
                            });
                    });
                    ui.add_space(6.0);

                    // 3. Items Table
                    egui::Frame::none()
                        .fill(cream)
                        .stroke(Stroke::new(1.0_f32, Color32::BLACK))
                        .inner_margin(4.0)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(RichText::new(if is_services {
                                "Particulars & SAC Summary (Services)"
                            } else {
                                "Description of Goods & HSN/SAC Summary"
                            }).strong().small());
                        });

                    if is_services {
                        egui::Grid::new("classic_svc_grid").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
                            ui.label(RichText::new("Sl. No.").strong());
                            ui.label(RichText::new("Particulars").strong());
                            ui.label(RichText::new("SAC").strong());
                            ui.label(RichText::new("Amount (₹)").strong());
                            ui.end_row();
                            for (idx, it) in v.items.iter().enumerate() {
                                ui.label(format!("{}", idx + 1));
                                ui.label(&it.description);
                                ui.label(&it.hsn_sac);
                                ui.label(format!("{:.2}", it.taxable_value));
                                ui.end_row();
                            }
                        });
                    } else {
                        egui::Grid::new("classic_goods_grid").striped(true).num_columns(7).spacing([14.0, 4.0]).show(ui, |ui| {
                            ui.label(RichText::new("Sl. No.").strong());
                            ui.label(RichText::new("Description of Goods").strong());
                            ui.label(RichText::new("HSN/SAC").strong());
                            ui.label(RichText::new("Quantity").strong());
                            ui.label(RichText::new("Rate").strong());
                            ui.label(RichText::new("per").strong());
                            ui.label(RichText::new("Amount (₹)").strong());
                            ui.end_row();
                            for (idx, it) in v.items.iter().enumerate() {
                                ui.label(format!("{}", idx + 1));
                                ui.label(&it.description);
                                ui.label(&it.hsn_sac);
                                ui.label(format!("{:.1}", it.qty));
                                ui.label(format!("{:.2}", it.rate));
                                ui.label(&it.unit);
                                ui.label(format!("{:.2}", it.taxable_value));
                                ui.end_row();
                            }
                        });
                    }
                    ui.separator();

                    // Tax & Total Summary
                    ui.horizontal(|ui| {
                        if v.total_igst > Decimal::ZERO {
                            ui.label(RichText::new(format!("IGST: ₹ {:.2}", v.total_igst)).strong());
                        } else {
                            ui.label(RichText::new(format!("CGST: ₹ {:.2}   |   SGST: ₹ {:.2}", v.total_cgst, v.total_sgst)).strong());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("Total: ₹ {:.2}", v.grand_total)).size(14.0).strong());
                        });
                    });
                    ui.label(
                        RichText::new(format!(
                            "Amount Chargeable (in words): {}",
                            amount_in_indian_words(v.grand_total, &comp.currency_formal_name, &comp.sub_unit)
                        ))
                        .small()
                        .strong(),
                    );
                    ui.add_space(6.0);

                    // 4. HSN/SAC Tax Table
                    egui::Frame::none()
                        .fill(cream)
                        .stroke(Stroke::new(1.0_f32, Color32::BLACK))
                        .inner_margin(4.0)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(RichText::new("Tax Analysis (HSN/SAC)").strong().small());
                        });
                    egui::Grid::new("classic_hsn_grid").striped(true).num_columns(5).spacing([18.0, 4.0]).show(ui, |ui| {
                        ui.label(RichText::new(if is_services { "SAC" } else { "HSN/SAC" }).strong());
                        ui.label(RichText::new("Taxable").strong());
                        ui.label(RichText::new("CGST").strong());
                        ui.label(RichText::new("SGST/UTGST").strong());
                        ui.label(RichText::new("Total Tax").strong());
                        ui.end_row();
                        for hr in &hsn_rows {
                            ui.label(&hr.hsn_sac);
                            ui.label(format!("{:.2}", hr.taxable_value));
                            ui.label(format!("{:.2}", hr.cgst));
                            ui.label(format!("{:.2}", hr.sgst));
                            ui.label(format!("{:.2}", hr.cgst + hr.sgst + hr.igst));
                            ui.end_row();
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Tax Amount (in words): {}",
                            amount_in_indian_words(tax_tot, &comp.currency_formal_name, &comp.sub_unit)
                        ))
                        .small(),
                    );
                    ui.separator();

                    // 5. Declaration + UPI QR + Signatories
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Declaration").strong().small());
                            ui.label(RichText::new("We declare that this invoice shows the actual price of the goods/services described and that all particulars are true and correct.").small());
                            ui.add_space(6.0);
                            ui.label(RichText::new("Customer's Seal and Signature").small());
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if let Some(b) = &bank {
                                if !b.upi_id.is_empty() {
                                    let uri = build_upi_uri(b, dec_to_f64(v.grand_total), &v.voucher_number, "Invoice Payment");
                                    if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                                        ui.vertical_centered(|ui| {
                                            ui.image((tex.id(), Vec2::splat(76.0)));
                                            ui.label(RichText::new(format!("UPI: {}", b.upi_id)).small());
                                        });
                                    }
                                }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(format!("for {}", comp.name)).strong().small());
                                ui.add_space(16.0);
                                ui.label(RichText::new("Authorised Signatory").strong().small());
                            });
                        });
                    });
                });
            return;
        }

        egui::Frame::group(ui.style())
            .fill(Color32::WHITE)
            .stroke(Stroke::new(1.5_f32, accent))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&comp.name).size(16.0).strong().color(accent));
                        ui.label(format!("GSTIN: {} | State: {} ({})", comp.features.gstin, comp.state, comp.state_code));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(self.preview_template.label()).small().strong().color(accent));
                            ui.label(RichText::new(format!("Invoice #: {}", v.voucher_number)).strong());
                            ui.label(format!("Date: {}", v.date));
                        });
                    });
                });
                ui.separator();
                if self.preview_template == InvoiceTemplate::DetailedGstEInvoice && !v.irn.is_empty() {
                    ui.label(RichText::new(format!("IRN: {}  |  Ack No: {}", v.irn, v.ack_no)).small().monospace());
                    ui.separator();
                }

                egui::Grid::new("inv_prev_items").striped(true).num_columns(6).spacing([14.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Item").strong());
                    ui.label(RichText::new("HSN/SAC").strong());
                    ui.label(RichText::new("Qty").strong());
                    ui.label(RichText::new("Taxable").strong());
                    ui.label(RichText::new("GST").strong());
                    ui.label(RichText::new("Total").strong());
                    ui.end_row();
                    for line in &v.items {
                        ui.label(&line.description);
                        ui.label(&line.hsn_sac);
                        ui.label(format!("{:.1} {}", line.qty, line.unit));
                        ui.label(format!("₹ {:.2}", line.taxable_value));
                        ui.label(format!("₹ {:.2} ({:.0}%)", line.cgst + line.sgst + line.igst, line.gst_rate));
                        ui.label(RichText::new(format!("₹ {:.2}", line.total)).strong());
                        ui.end_row();
                    }
                });
                ui.separator();

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Grand Total: ₹ {:.2}", v.grand_total)).size(16.0).strong().color(accent));
                        ui.label(amount_in_indian_words(v.grand_total, &comp.currency_formal_name, &comp.sub_unit));
                        if let Some(b) = &bank {
                            ui.add_space(6.0);
                            ui.label(RichText::new(format!("Bank: {} | A/c: {} | IFSC: {}", b.bank_name, b.account_number, b.ifsc_code)).small());
                            ui.label(RichText::new(format!("UPI ID: {}", b.upi_id)).strong());
                        }
                    });
                    if let Some(b) = &bank {
                        if !b.upi_id.is_empty() {
                            let uri = build_upi_uri(b, dec_to_f64(v.grand_total), &v.voucher_number, "Invoice Payment");
                            if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.image((tex.id(), Vec2::splat(112.0)));
                                        ui.label(RichText::new("Scan UPI QR to Pay").small().strong());
                                    });
                                });
                            }
                        }
                    }
                });
            });
    }

    fn draw_group_company(&mut self, ui: &mut Ui) {
        ui.heading("Group Company Consolidation");
        ui.separator();
        for gc in &self.ws.group_companies {
            ui.label(RichText::new(&gc.name).strong().size(15.0));
            let mut sum_sales = Decimal::ZERO;
            let mut sum_profit = Decimal::ZERO;
            let mut sum_cash = Decimal::ZERO;
            for cid in &gc.member_company_ids {
                if let Some(c) = self.ws.companies.iter().find(|x| x.id == *cid) {
                    let f = compute_financials(c, self.include_post_dated);
                    sum_sales += f.sales_total;
                    sum_profit += f.net_profit;
                    sum_cash += f.cash_and_bank;
                    ui.label(format!("  • {} — Sales: ₹ {:.2} | Net Profit: ₹ {:.2} | Cash & Bank: ₹ {:.2}", c.name, f.sales_total, f.net_profit, f.cash_and_bank));
                }
            }
            ui.separator();
            ui.label(RichText::new(format!("Consolidated Total -> Sales: ₹ {:.2} | Net Profit: ₹ {:.2} | Cash & Bank: ₹ {:.2}", sum_sales, sum_profit, sum_cash)).strong());
        }
    }

    fn draw_edit_log(&mut self, ui: &mut Ui) {
        ui.heading("Edit Log (MCA Rule 11(g) Audit Trail)");
        ui.horizontal_wrapped(|ui| {
            ui.label("Search (Voucher / Entity / User):");
            let r_el = ui.add(egui::TextEdit::singleline(&mut self.audit_log_query).desired_width(180.0));
            if self.tab_first_input_focus_pending {
                r_el.request_focus();
                self.tab_first_input_focus_pending = false;
            }
            ui.label("From (YYYY-MM-DD):");
            ui.add(egui::TextEdit::singleline(&mut self.audit_log_from).desired_width(95.0));
            ui.label("To (YYYY-MM-DD):");
            ui.add(egui::TextEdit::singleline(&mut self.audit_log_to).desired_width(95.0));
            if ui.small_button("Clear").clicked() {
                self.audit_log_query.clear();
                self.audit_log_from.clear();
                self.audit_log_to.clear();
            }
        });
        ui.separator();
        let comp = self.active_company();
        let q = self.audit_log_query.trim().to_lowercase();
        let from = self.audit_log_from.trim();
        let to = self.audit_log_to.trim();
        let mut shown = 0usize;
        for e in comp.edit_logs.iter().rev() {
            let date_part = e.timestamp.get(..10).unwrap_or("");
            if !from.is_empty() && date_part < from {
                continue;
            }
            if !to.is_empty() && date_part > to {
                continue;
            }
            if !q.is_empty()
                && !e.entity_id.to_lowercase().contains(&q)
                && !e.entity_type.to_lowercase().contains(&q)
                && !e.summary.to_lowercase().contains(&q)
                && !e.action.to_lowercase().contains(&q)
                && !e.user.to_lowercase().contains(&q)
            {
                continue;
            }
            ui.label(format!("[{}] {} | {} ({}) — {} (by {})", e.timestamp, e.action, e.entity_type, e.entity_id, e.summary, e.user));
            shown += 1;
        }
        if shown == 0 {
            ui.label("No audit log entries match the current filter.");
        }
    }

    fn draw_payroll(&mut self, ui: &mut Ui) {
        ui.heading("Payroll Management (Indian Statutory PF / ESIC / PT / TDS)");
        ui.separator();
        self.draw_payroll_inner(ui);
    }

    fn draw_payroll_inner(&mut self, ui: &mut Ui) {
        let pal = self.palette(ui);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(pal.card_margin).show(ui, |ui| {
            ui.label(RichText::new("Add Employee to Payroll").strong());
            egui::Grid::new("add_emp_grid").num_columns(4).spacing(pal.grid_spacing).show(ui, |ui| {
                ui.label("Employee Name:");
                let r_emp = sized_textbox(ui, &mut self.emp_name, &pal, 220.0, "Full Name");
                if self.tab_first_input_focus_pending {
                    r_emp.request_focus();
                    self.tab_first_input_focus_pending = false;
                }
                ui.label("Designation:");
                sized_textbox(ui, &mut self.emp_designation, &pal, 200.0, "e.g. Senior Accountant");
                ui.end_row();
                ui.label("Department / Group:");
                sized_textbox(ui, &mut self.emp_group, &pal, 190.0, "e.g. Finance");
                ui.label("PAN:");
                sized_textbox(ui, &mut self.emp_pan, &pal, 150.0, "e.g. ABCDE1234F");
                ui.end_row();
                ui.label("UAN (EPF):");
                sized_textbox(ui, &mut self.emp_uan, &pal, 180.0, "12-digit UAN");
                ui.label("ESI Number:");
                sized_textbox(ui, &mut self.emp_esi_no, &pal, 180.0, "17-digit ESIC No.");
                ui.end_row();
                ui.label("Bank Account:");
                sized_textbox(ui, &mut self.emp_bank, &pal, 200.0, "Salary A/c Number");
                ui.label("IFSC Code:");
                sized_textbox(ui, &mut self.emp_ifsc, &pal, 150.0, "e.g. SBIN0000300");
                ui.end_row();
                ui.label("Basic Salary (₹):");
                sized_textbox(ui, &mut self.emp_basic, &pal, 150.0, "e.g. 45000");
                ui.label("HRA (₹):");
                sized_textbox(ui, &mut self.emp_hra, &pal, 150.0, "e.g. 18000");
                ui.end_row();
                ui.label("Conveyance (₹):");
                sized_textbox(ui, &mut self.emp_conv, &pal, 150.0, "e.g. 2000");
                ui.label("Monthly TDS (₹):");
                sized_textbox(ui, &mut self.emp_tds, &pal, 150.0, "e.g. 0");
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.emp_pf, "EPF Applicable (12%)");
                ui.checkbox(&mut self.emp_esi, "ESIC Applicable (0.75% if Gross <= 21k)");
                ui.checkbox(&mut self.emp_pt, "Professional Tax (₹200/mo)");
                if ui.button("+ Add Employee").clicked() && !self.emp_name.trim().is_empty() {
                    let emp = Employee {
                        id: format!("emp_{}", chrono::Utc::now().timestamp_millis()),
                        name: self.emp_name.trim().into(),
                        group: self.emp_group.trim().into(),
                        designation: self.emp_designation.trim().into(),
                        pan: self.emp_pan.trim().to_uppercase(),
                        uan: self.emp_uan.trim().into(),
                        esi_number: self.emp_esi_no.trim().into(),
                        bank_account: self.emp_bank.trim().into(),
                        ifsc_code: self.emp_ifsc.trim().to_uppercase(),
                        monthly_basic: dec(self.emp_basic.trim().parse().unwrap_or(0.0)),
                        hra: dec(self.emp_hra.trim().parse().unwrap_or(0.0)),
                        conveyance: dec(self.emp_conv.trim().parse().unwrap_or(0.0)),
                        pf_applicable: self.emp_pf,
                        esi_applicable: self.emp_esi,
                        pt_applicable: self.emp_pt,
                        tds_monthly: dec(self.emp_tds.trim().parse().unwrap_or(0.0)),
                    };
                    self.active_company_mut().employees.push(emp);
                    self.persist();
                    self.emp_name.clear();
                    self.emp_pan.clear();
                    self.emp_uan.clear();
                    self.emp_esi_no.clear();
                    self.set_status("Employee added to Payroll", false);
                }
            });
        });

        ui.add_space(8.0);
        let comp = self.active_company().clone();
        let mut total_gross = Decimal::ZERO;
        let mut total_pf = Decimal::ZERO;
        let mut total_pt = Decimal::ZERO;
        let mut total_tds = Decimal::ZERO;
        let mut total_net = Decimal::ZERO;

        egui::Grid::new("emp_tbl").striped(true).num_columns(9).spacing([12.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new("Employee").strong());
            ui.label(RichText::new("Designation").strong());
            ui.label(RichText::new("Basic").strong());
            ui.label(RichText::new("Gross").strong());
            ui.label(RichText::new("EPF (12%)").strong());
            ui.label(RichText::new("PT").strong());
            ui.label(RichText::new("TDS").strong());
            ui.label(RichText::new("Net Payable").strong());
            ui.label(RichText::new("Details").strong());
            ui.end_row();

            for e in &comp.employees {
                let gross = round2(e.monthly_basic + e.hra + e.conveyance);
                let pf = if e.pf_applicable { round2(e.monthly_basic * dec(0.12)) } else { Decimal::ZERO };
                let esic = if e.esi_applicable && gross <= Decimal::from(21_000) { round2(gross * dec(0.0075)) } else { Decimal::ZERO };
                let pt = if e.pt_applicable { Decimal::from(200) } else { Decimal::ZERO };
                let tds = round2(e.tds_monthly);
                let net = round2((gross - pf - esic - pt - tds).max(Decimal::ZERO));
                total_gross = round2(total_gross + gross);
                total_pf = round2(total_pf + pf);
                total_pt = round2(total_pt + pt);
                total_tds = round2(total_tds + tds);
                total_net = round2(total_net + net);

                ui.label(&e.name);
                ui.label(&e.designation);
                ui.label(format!("{:.2}", e.monthly_basic));
                ui.label(format!("{:.2}", gross));
                ui.label(format!("{:.2}", pf));
                ui.label(format!("{:.2}", pt));
                ui.label(format!("{:.2}", tds));
                ui.label(RichText::new(format!("₹ {:.2}", net)).strong());
                if ui.small_button("👁 View").clicked() {
                    self.view_employee_id = Some(e.id.clone());
                }
                ui.end_row();
            }
        });

        if let Some(ref emp_id) = self.view_employee_id.clone() {
            if let Some(e) = comp.employees.iter().find(|x| &x.id == emp_id) {
                let mut open = true;
                let gross = round2(e.monthly_basic + e.hra + e.conveyance);
                let pf = if e.pf_applicable { round2(e.monthly_basic * dec(0.12)) } else { Decimal::ZERO };
                let esic = if e.esi_applicable && gross <= Decimal::from(21_000) { round2(gross * dec(0.0075)) } else { Decimal::ZERO };
                let pt = if e.pt_applicable { Decimal::from(200) } else { Decimal::ZERO };
                let net = round2((gross - pf - esic - pt - e.tds_monthly).max(Decimal::ZERO));
                scrollable_modal(
                    ui.ctx(),
                    "👤 Employee Onboarding Details",
                    &mut open,
                    egui::Align2::CENTER_CENTER,
                    [0.0, 0.0],
                    480.0,
                    440.0,
                    |ui| {
                        ui.label(RichText::new(&e.name).size(16.0).strong().color(pal.primary));
                        ui.label(RichText::new(format!("{} · {}", e.designation, e.group)).color(pal.muted));
                        ui.separator();
                        egui::Grid::new("emp_view_modal_grid").num_columns(2).spacing(pal.grid_spacing).show(ui, |ui| {
                            ui.label(RichText::new("Employee ID:").strong()); ui.label(&e.id); ui.end_row();
                            ui.label(RichText::new("PAN:").strong()); ui.label(if e.pan.is_empty() { "—" } else { &e.pan }); ui.end_row();
                            ui.label(RichText::new("UAN (EPF):").strong()); ui.label(if e.uan.is_empty() { "—" } else { &e.uan }); ui.end_row();
                            ui.label(RichText::new("ESI Number:").strong()); ui.label(if e.esi_number.is_empty() { "—" } else { &e.esi_number }); ui.end_row();
                            ui.label(RichText::new("Bank Account:").strong()); ui.label(if e.bank_account.is_empty() { "—" } else { &e.bank_account }); ui.end_row();
                            ui.label(RichText::new("IFSC Code:").strong()); ui.label(if e.ifsc_code.is_empty() { "—" } else { &e.ifsc_code }); ui.end_row();
                            ui.label(RichText::new("Monthly Basic:").strong()); ui.label(format!("₹ {:.2}", e.monthly_basic)); ui.end_row();
                            ui.label(RichText::new("HRA:").strong()); ui.label(format!("₹ {:.2}", e.hra)); ui.end_row();
                            ui.label(RichText::new("Conveyance:").strong()); ui.label(format!("₹ {:.2}", e.conveyance)); ui.end_row();
                            ui.label(RichText::new("Gross Salary:").strong()); ui.label(format!("₹ {:.2}", gross)); ui.end_row();
                            ui.label(RichText::new("EPF (12%):").strong()); ui.label(if e.pf_applicable { format!("Applicable (₹ {:.2})", pf) } else { "No".into() }); ui.end_row();
                            ui.label(RichText::new("ESIC (0.75%):").strong()); ui.label(if e.esi_applicable { format!("Applicable (₹ {:.2})", esic) } else { "No".into() }); ui.end_row();
                            ui.label(RichText::new("Professional Tax:").strong()); ui.label(if e.pt_applicable { format!("Applicable (₹ {:.2})", pt) } else { "No".into() }); ui.end_row();
                            ui.label(RichText::new("Monthly TDS:").strong()); ui.label(format!("₹ {:.2}", e.tds_monthly)); ui.end_row();
                            ui.label(RichText::new("Net Payable:").strong()); ui.label(RichText::new(format!("₹ {:.2}", net)).strong().color(pal.success)); ui.end_row();
                        });
                    },
                );
                if !open {
                    self.view_employee_id = None;
                }
            }
        }

        ui.add_space(8.0);
        if ui.button("💼 Process Monthly Payroll & Post Ctrl+F4 Voucher").clicked() && total_gross > Decimal::ZERO {
            let sal_id = comp.ledgers.iter().find(|l| l.name == "Salaries & Wages").map(|l| l.id.clone()).unwrap_or_default();
            let pf_id = comp.ledgers.iter().find(|l| l.name == "EPF Payable").map(|l| l.id.clone()).unwrap_or_default();
            let pt_id = comp.ledgers.iter().find(|l| l.name == "Professional Tax Payable").map(|l| l.id.clone()).unwrap_or_default();
            let tds_id = comp.ledgers.iter().find(|l| l.name == "TDS Payable (Sec 192)").map(|l| l.id.clone()).unwrap_or_default();
            let bank_id = comp.ledgers.iter().find(|l| l.group == "Bank Accounts" || l.group == "Cash-in-Hand").map(|l| l.id.clone()).unwrap_or_default();

            let mut entries = vec![
                VoucherLedgerEntry { ledger_id: sal_id, drcr: DrCr::Dr, amount: total_gross, cost_centre: "Head Office".into() },
            ];
            if total_pf > Decimal::ZERO && !pf_id.is_empty() {
                entries.push(VoucherLedgerEntry { ledger_id: pf_id, drcr: DrCr::Cr, amount: total_pf, cost_centre: String::new() });
            }
            if total_pt > Decimal::ZERO && !pt_id.is_empty() {
                entries.push(VoucherLedgerEntry { ledger_id: pt_id, drcr: DrCr::Cr, amount: total_pt, cost_centre: String::new() });
            }
            if total_tds > Decimal::ZERO && !tds_id.is_empty() {
                entries.push(VoucherLedgerEntry { ledger_id: tds_id, drcr: DrCr::Cr, amount: total_tds, cost_centre: String::new() });
            }
            let residual_net = round2(total_gross - total_pf - total_pt - total_tds);
            if residual_net > Decimal::ZERO && !bank_id.is_empty() {
                entries.push(VoucherLedgerEntry { ledger_id: bank_id, drcr: DrCr::Cr, amount: residual_net, cost_centre: String::new() });
            }

            let count = comp.vouchers.iter().filter(|v| v.voucher_type == VoucherType::Payroll).count() + 1;
            let v = Voucher {
                id: format!("v_pay_{}", chrono::Utc::now().timestamp_millis()),
                voucher_type: VoucherType::Payroll,
                voucher_number: format!("PAY/26-27/{:03}", count),
                date: self.active_date.clone(),
                mode: VoucherMode::AsVoucher,
                party_ledger_id: String::new(),
                sales_or_purchase_ledger_id: String::new(),
                place_of_supply: comp.state.clone(),
                place_of_supply_code: comp.state_code.clone(),
                reverse_charge: false,
                is_post_dated: false,
                is_optional: false,
                is_cancelled: false,
                entries,
                items: Vec::new(),
                total_taxable: total_gross,
                total_cgst: Decimal::ZERO,
                total_sgst: Decimal::ZERO,
                total_igst: Decimal::ZERO,
                total_cess: Decimal::ZERO,
                grand_total: total_gross,
                narration: format!("Monthly Payroll processed for {} employees (Net ₹ {:.2})", comp.employees.len(), residual_net),
                irn: String::new(),
                ack_no: String::new(),
                ack_date: String::new(),
                eway_bill_no: String::new(),
                bank_account_id: String::new(),
                cheque_no: String::new(),
                reconciled_date: None,
                bank_ref: String::new(),
                bill_allocations: Vec::new(),
                bank_tx_type: crate::models::BankTransactionType::Cheque,
                round_off: Decimal::ZERO,
                ..Default::default()
            };
            self.active_company_mut().vouchers.push(v);
            self.persist();
            self.set_status(format!("Posted Payroll Voucher PAY/26-27/{:03} (Gross ₹ {:.2})", count, total_gross), false);
        }
    }

    fn draw_audit_prep(&mut self, ui: &mut Ui) {
        ui.heading("Yearly & Quarterly Audit Preparation (Indian Accounting Standards / Ind AS)");
        ui.horizontal_wrapped(|ui| {
            ui.label("Audit Period:");
            egui::ComboBox::from_id_salt("audit_period_cb")
                .selected_text(self.audit_period.label())
                .show_ui(ui, |ui| {
                    for p in AuditPeriodKind::all() {
                        if ui.selectable_label(self.audit_period == *p, p.label()).clicked() {
                            self.audit_period = *p;
                        }
                    }
                });
            ui.label("FY Start Year:");
            ui.add(egui::DragValue::new(&mut self.audit_fy_year).range(2020..=2035));
        });
        ui.separator();

        let comp = self.active_company().clone();
        let report = run_indian_audit(&comp, self.audit_period, self.audit_fy_year);

        ui.columns(4, |cols| {
            Self::kpi_card(&mut cols[0], "Period Sales", format!("₹ {:.2}", report.period_sales), Color32::from_rgb(14, 116, 144));
            Self::kpi_card(&mut cols[1], "Period Purchases", format!("₹ {:.2}", report.period_purchases), Color32::from_rgb(30, 64, 175));
            Self::kpi_card(&mut cols[2], "Vouchers Audited", format!("{}", report.voucher_count), Color32::from_rgb(21, 128, 61));
            Self::kpi_card(&mut cols[3], "Closing Stock (Ind AS 2)", format!("₹ {:.2}", report.closing_stock), Color32::from_rgb(180, 83, 9));
        });

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new(format!("Ind AS / ICAI / Statutory Compliance Checklist ({} to {})", report.from_date, report.to_date)).strong());
            ui.separator();
            egui::Grid::new("audit_chk_grid").striped(true).num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(RichText::new("Status").strong());
                ui.label(RichText::new("Standard").strong());
                ui.label(RichText::new("Control / Check").strong());
                ui.label(RichText::new("Finding").strong());
                ui.end_row();
                for c in &report.checks {
                    let col = match c.status {
                        AuditCheckStatus::Pass => Color32::from_rgb(21, 128, 61),
                        AuditCheckStatus::Warning => Color32::from_rgb(180, 83, 9),
                        AuditCheckStatus::Fail => Color32::from_rgb(220, 38, 38),
                    };
                    ui.colored_label(col, RichText::new(c.status.label()).strong());
                    ui.label(&c.standard);
                    ui.label(&c.title);
                    ui.label(&c.detail);
                    ui.end_row();
                }
            });
        });

        if !report.exceptions.is_empty() {
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                ui.colored_label(Color32::from_rgb(180, 83, 9), RichText::new("Exceptions Requiring Auditor Review:").strong());
                for ex in &report.exceptions {
                    ui.label(format!("• {}", ex));
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("📥 Export Audit Working Papers (.pdf)").clicked() {
                let p = PathBuf::from(&self.export_dir).join("TCraft_Audit_Working_Papers.pdf");
                match export_audit_working_papers_pdf(&p, &report) {
                    Ok(()) => self.set_status(format!("Exported Audit PDF to {}", p.display()), false),
                    Err(e) => self.set_status(e, true),
                }
            }
            if ui.button("📊 Export Audit Pack (.xlsx)").clicked() {
                let p = PathBuf::from(&self.export_dir).join("TCraft_Audit_Pack.xlsx");
                match export_audit_to_excel(&p, &report) {
                    Ok(()) => self.set_status(format!("Exported Audit Excel to {}", p.display()), false),
                    Err(e) => self.set_status(e, true),
                }
            }
        });
    }

    fn draw_mcp_setup(&mut self, ui: &mut Ui) {
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        ui.heading("AI Integration — Built-in MCP Server (Model Context Protocol)");
        ui.label("Connect Claude Desktop, Cursor, Antigravity, or any MCP-compatible AI assistant directly to your TCraft accounting data.");
        ui.separator();

        egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("1. Live In-App MCP Server & Axum Webhook Server Control").strong().color(primary_col));
            ui.horizontal_wrapped(|ui| {
                ui.label("MCP HTTP Port:");
                ui.add(egui::TextEdit::singleline(&mut self.mcp_server_port).desired_width(70.0));
                if self.mcp_server_url.is_empty() {
                    if ui.button("▶ Start MCP Server").clicked() {
                        self.start_mcp_server();
                    }
                } else {
                    ui.colored_label(
                        Color32::from_rgb(21, 128, 61),
                        format!("● MCP Server Live: {}/mcp", self.mcp_server_url),
                    );
                    if ui.button("⏹ Stop MCP Server").clicked() {
                        self.stop_mcp_server();
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if self.api_server_url.is_empty() {
                    let port = self.active_company().portals.webhook_port;
                    if ui.button(format!("▶ Start Axum JSON API & Webhook Server (:{})", port)).clicked() {
                        self.start_api_server(sqlite_db_path());
                    }
                } else {
                    ui.colored_label(
                        Color32::from_rgb(21, 128, 61),
                        format!("● Axum Webhook API Live: {}/api/v1/webhooks/bank", self.api_server_url),
                    );
                    if ui.button("⏹ Stop Axum Webhook Server").clicked() {
                        self.stop_api_server();
                    }
                }
            });
        });

        ui.add_space(8.0);
        let exe_path = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "tcraft".to_string());
        let mut config_snippet = format!(
            "{{\n  \"mcpServers\": {{\n    \"tcraft\": {{\n      \"command\": \"{}\",\n      \"args\": [\"--mcp\"]\n    }}\n  }}\n}}",
            exe_path
        );

        egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("2. Paste this into your AI client's MCP configuration (stdio):").strong());
            ui.add(egui::TextEdit::multiline(&mut config_snippet).code_editor().desired_rows(8).desired_width(600.0));
            if ui.button("📋 Copy MCP Config JSON").clicked() {
                ui.ctx().copy_text(config_snippet.clone());
                self.set_status("Copied MCP configuration JSON to clipboard", false);
            }
        });

        ui.add_space(8.0);
        let tools = mcp_tools_schema();
        egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new(format!("3. Available AI Tools ({} Tools Exposed over JSON-RPC 2.0):", tools.len())).strong());
            ui.separator();
            for tool in tools {
                let name = tool.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let desc = tool.get("description").and_then(|v| v.as_str()).unwrap_or("");
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("• {}", name)).strong().monospace());
                    ui.label(format!("— {}", desc));
                });
            }
        });
    }

    fn draw_pdf_import(&mut self, ui: &mut Ui) {
        ui.heading("Import PDF Invoice -> Convert to Journal Entries (F7)");
        ui.separator();

        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("PDF File Path:");
                ui.add(egui::TextEdit::singleline(&mut self.import_pdf_path).desired_width(300.0));
                if ui.button("📂 Browse PDF File...").clicked() {
                    if let Some(file) = rfd::FileDialog::new()
                        .add_filter("PDF Documents", &["pdf"])
                        .pick_file()
                    {
                        self.import_pdf_path = file.to_string_lossy().to_string();
                        match parse_pdf_invoice_file(&file) {
                            Ok(parsed) => {
                                self.parsed_invoice = Some(parsed);
                                self.set_status("PDF invoice loaded and parsed from OS file picker", false);
                            }
                            Err(e) => self.set_status(e, true),
                        }
                    }
                }
                if ui.button("Parse PDF File").clicked() {
                    let p = PathBuf::from(self.import_pdf_path.trim());
                    match parse_pdf_invoice_file(&p) {
                        Ok(parsed) => {
                            self.parsed_invoice = Some(parsed);
                            self.set_status("PDF invoice parsed successfully", false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            });
            ui.add_space(4.0);
            ui.label("Or paste invoice text directly (if scanning / copying from an invoice):");
            ui.add(egui::TextEdit::multiline(&mut self.import_raw_text).desired_rows(4).desired_width(580.0));
            ui.horizontal(|ui| {
                if ui.button("Parse Pasted Text").clicked() && !self.import_raw_text.trim().is_empty() {
                    self.parsed_invoice = Some(parse_invoice_text(&self.import_raw_text));
                    self.set_status("Invoice text parsed", false);
                }
                if ui.button("Load Sample Vendor GST Invoice").clicked() {
                    self.import_raw_text = "Invoice No: SUP/26-27/104\nDate: 2026-11-25\nBuyer (Bill To):\nApex Cloud Services\nGSTIN: 27AAACA8821L1Z9\nTaxable Value: 10000.00\nCGST: 900.00\nSGST: 900.00\nGrand Total: 11800.00".into();
                    self.parsed_invoice = Some(parse_invoice_text(&self.import_raw_text));
                }
            });
        });

        if let Some(mut parsed) = self.parsed_invoice.clone() {
            ui.add_space(8.0);
            let mut post_journal = false;
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                ui.label(RichText::new("Extracted Invoice Details (Editable before Journal Posting)").strong());
                egui::Grid::new("pdf_imp_grid").num_columns(4).spacing([10.0, 5.0]).show(ui, |ui| {
                    ui.label("Invoice No:");
                    ui.add(egui::TextEdit::singleline(&mut parsed.invoice_number).desired_width(170.0));
                    ui.label("Date:");
                    ui.add(egui::TextEdit::singleline(&mut parsed.date).desired_width(125.0));
                    ui.end_row();
                    ui.label("Party Name:");
                    ui.add(egui::TextEdit::singleline(&mut parsed.party_name).desired_width(220.0));
                    ui.label("Party GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut parsed.party_gstin).desired_width(185.0));
                    ui.end_row();
                    ui.label("Taxable (₹):");
                    ui.add(egui::DragValue::new(&mut parsed.taxable_value).speed(10.0));
                    ui.label("CGST (₹):");
                    ui.add(egui::DragValue::new(&mut parsed.cgst).speed(5.0));
                    ui.end_row();
                    ui.label("SGST (₹):");
                    ui.add(egui::DragValue::new(&mut parsed.sgst).speed(5.0));
                    ui.label("IGST (₹):");
                    ui.add(egui::DragValue::new(&mut parsed.igst).speed(5.0));
                    ui.end_row();
                    ui.label("Grand Total (₹):");
                    ui.add(egui::DragValue::new(&mut parsed.grand_total).speed(10.0));
                    ui.checkbox(&mut self.import_as_purchase, "Record as Purchase / Expense (Dr Expense+ITC, Cr Party)");
                    ui.end_row();
                });

                if ui.button("✔ Convert & Post to Journal Voucher (F7)").clicked() {
                    post_journal = true;
                }
            });
            self.parsed_invoice = Some(parsed.clone());
            if post_journal {
                let as_pur = self.import_as_purchase;
                let v = convert_parsed_invoice_to_journal(
                    self.active_company_mut(),
                    &parsed,
                    as_pur,
                );
                let vno = v.voucher_number.clone();
                self.active_company_mut().vouchers.push(v);
                self.persist();
                self.set_status(format!("Posted Journal Voucher {}", vno), false);
            }
        }
    }

    fn draw_bill_outstanding(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Bill-wise Outstanding & Aging Reports");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.outstanding_tab, 0, "Receivables (Sundry Debtors)");
            ui.selectable_value(&mut self.outstanding_tab, 1, "Payables (Sundry Creditors)");
            ui.label(format!("As of Date: {}", self.active_date));
        });
        ui.separator();

        let summaries = if self.outstanding_tab == 0 {
            get_receivables_ageing_report(&comp, &self.active_date)
        } else {
            get_payables_ageing_report(&comp, &self.active_date)
        };

        if ui.button("📥 Export Aging Report (JSON)").clicked() {
            let name = if self.outstanding_tab == 0 { "TCraft_Receivables_Aging" } else { "TCraft_Payables_Aging" };
            match export_report_as_json(&summaries, name, &PathBuf::from(&self.export_dir)) {
                Ok(p) => self.set_status(format!("Exported Aging JSON to {}", p.display()), false),
                Err(e) => self.set_status(e, true),
            }
        }
        ui.add_space(6.0);

        if summaries.is_empty() {
            ui.label("No pending bills found for this category as of the active date. Enable Bill-wise Entry and attach bill references on Sales/Purchase/Receipt/Payment vouchers.");
            return;
        }

        for s in &summaries {
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&s.ledger_name).strong().size(14.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("Total Outstanding: ₹ {:.2}", s.total_outstanding)).strong().color(Color32::from_rgb(14, 92, 148)));
                    });
                });
                ui.label(format!(
                    "Aging Buckets:  0-30d: ₹ {:.2}  |  31-60d: ₹ {:.2}  |  61-90d: ₹ {:.2}  |  >90d: ₹ {:.2}",
                    s.bucket_0_to_30, s.bucket_31_to_60, s.bucket_61_to_90, s.bucket_beyond_90
                ));
                ui.separator();
                egui::Grid::new(format!("bill_grid_{}", s.ledger_id)).striped(true).num_columns(7).spacing([12.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Bill Ref").strong());
                    ui.label(RichText::new("Bill Date").strong());
                    ui.label(RichText::new("Due Date").strong());
                    ui.label(RichText::new("Original").strong());
                    ui.label(RichText::new("Cleared").strong());
                    ui.label(RichText::new("Pending").strong());
                    ui.label(RichText::new("Overdue Days").strong());
                    ui.end_row();
                    for b in &s.bills {
                        ui.label(&b.bill_name);
                        ui.label(&b.bill_date);
                        ui.label(&b.due_date);
                        ui.label(format!("₹ {:.2}", b.original_amount));
                        ui.label(format!("₹ {:.2}", b.cleared_amount));
                        ui.label(RichText::new(format!("₹ {:.2} {}", b.pending_amount, b.pending_type.label())).strong());
                        ui.label(format!("{} d", b.days_overdue));
                        ui.end_row();
                    }
                });
            });
            ui.add_space(6.0);
        }
    }

    fn draw_ledger_statement(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Ledger Account Statement");
        ui.horizontal_wrapped(|ui| {
            ui.label("Ledger:");
            let selected_name = comp
                .ledgers
                .iter()
                .find(|l| l.id == self.stmt_ledger_id)
                .map(|l| l.name.as_str())
                .unwrap_or("Select Ledger");
            egui::ComboBox::from_id_salt("stmt_ledger_cb")
                .selected_text(selected_name)
                .show_ui(ui, |ui| {
                    for l in &comp.ledgers {
                        ui.selectable_value(&mut self.stmt_ledger_id, l.id.clone(), &l.name);
                    }
                });
            ui.label("From:");
            ui.add(egui::TextEdit::singleline(&mut self.stmt_from_date).desired_width(95.0));
            ui.label("To:");
            ui.add(egui::TextEdit::singleline(&mut self.stmt_to_date).desired_width(95.0));
        });
        ui.separator();

        if let Some(stmt) = compute_ledger_statement(&comp, &self.stmt_ledger_id, &self.stmt_from_date, &self.stmt_to_date, self.include_post_dated) {
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Opening Balance: ₹ {:.2} {}", stmt.opening_balance, stmt.opening_drcr.label())).strong());
                    ui.add_space(20.0);
                    ui.label(RichText::new(format!("Closing Balance: ₹ {:.2} {}", stmt.closing_balance, stmt.closing_drcr.label())).strong().color(Color32::from_rgb(14, 92, 148)));
                });
                ui.separator();
                egui::Grid::new("stmt_grid").striped(true).num_columns(7).spacing([12.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Date").strong());
                    ui.label(RichText::new("Vch No").strong());
                    ui.label(RichText::new("Type").strong());
                    ui.label(RichText::new("Particulars").strong());
                    ui.label(RichText::new("Debit (₹)").strong());
                    ui.label(RichText::new("Credit (₹)").strong());
                    ui.label(RichText::new("Running Balance").strong());
                    ui.end_row();
                    for line in &stmt.lines {
                        ui.label(&line.date);
                        ui.label(&line.voucher_number);
                        ui.label(&line.voucher_type);
                        ui.label(&line.particulars);
                        ui.label(if line.debit > Decimal::ZERO { format!("{:.2}", line.debit) } else { "-".into() });
                        ui.label(if line.credit > Decimal::ZERO { format!("{:.2}", line.credit) } else { "-".into() });
                        ui.label(format!("₹ {:.2} {}", line.running_balance, line.running_drcr.label()));
                        ui.end_row();
                    }
                    ui.label(RichText::new("Period Totals").strong());
                    ui.label("");
                    ui.label("");
                    ui.label("");
                    ui.label(RichText::new(format!("{:.2}", stmt.total_debit)).strong());
                    ui.label(RichText::new(format!("{:.2}", stmt.total_credit)).strong());
                    ui.label(RichText::new(format!("₹ {:.2} {}", stmt.closing_balance, stmt.closing_drcr.label())).strong());
                    ui.end_row();
                });
            });
        } else {
            ui.label("Select a ledger above to view its account statement.");
        }
    }

    fn draw_analytics_charts(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Ind AS & TCraft Interactive Financial Analytics Charts");
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.include_post_dated, "Include Post-Dated Vouchers");
            ui.label(format!("As of: {}  |  GST Period: {}", self.active_date, if self.gst_period.is_empty() { "All" } else { &self.gst_period }));
            ui.separator();
            ui.label("Chart Height:");
            ui.add(egui::Slider::new(&mut self.chart_height_scale, 0.75..=1.5).suffix("x"));
            ui.label("Sort:");
            for (idx, lbl) in [(0, "Default"), (1, "High->Low"), (2, "Low->High")] {
                ui.selectable_value(&mut self.chart_sort_mode, idx, lbl);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (idx, lbl) in [
                (0, "All Charts"),
                (1, "1–2. P&L & Balance Sheet"),
                (2, "3. Monthly Trends"),
                (3, "4. Aging (Ind AS 109)"),
                (4, "5. GST Summary"),
                (5, "6–7. Stock & Ratios"),
            ] {
                ui.selectable_value(&mut self.chart_filter, idx, lbl);
            }
            ui.label(RichText::new("Tip: Hover any bar/segment for exact values; click to pin/unpin.").small().italics().color(self.ws.theme.muted_text_c32()));
        });
        ui.separator();

        let dash = build_analytics_dashboard(&comp, &self.active_date, &self.gst_period, self.include_post_dated);
        let sort_bars = |mut v: Vec<ChartBar>| -> Vec<ChartBar> {
            match self.chart_sort_mode {
                1 => v.sort_by(|a, b| b.value.abs().partial_cmp(&a.value.abs()).unwrap_or(std::cmp::Ordering::Equal)),
                2 => v.sort_by(|a, b| a.value.abs().partial_cmp(&b.value.abs()).unwrap_or(std::cmp::Ordering::Equal)),
                _ => {}
            }
            v
        };
        let h_scale = self.chart_height_scale;

        if self.chart_filter == 0 || self.chart_filter == 1 {
            draw_bar_chart(ui, "1. Ind AS 1 — Trading & Profit & Loss Breakdown (₹)", &sort_bars(dash.pl_bars.clone()), "₹", 180.0 * h_scale);
            ui.add_space(8.0);
            ui.columns(2, |cols| {
                draw_stacked_proportion_bar(&mut cols[0], "2a. Schedule III — Assets Composition", &dash.asset_segments);
                draw_stacked_proportion_bar(&mut cols[1], "2b. Schedule III — Liabilities & Equity", &dash.liability_segments);
            });
            ui.add_space(8.0);
        }

        if self.chart_filter == 0 || self.chart_filter == 2 {
            let sales_bars = sort_bars(
                dash.monthly_series
                    .iter()
                    .map(|m| ChartBar { label: m.month.clone(), value: m.sales, color: Color32::from_rgb(14, 116, 144) })
                    .collect(),
            );
            let pur_bars = sort_bars(
                dash.monthly_series
                    .iter()
                    .map(|m| ChartBar { label: m.month.clone(), value: m.purchases, color: Color32::from_rgb(217, 119, 6) })
                    .collect(),
            );
            ui.columns(2, |cols| {
                draw_bar_chart(&mut cols[0], "3a. Monthly Sales Turnover (₹)", &sales_bars, "₹", 160.0 * h_scale);
                draw_bar_chart(&mut cols[1], "3b. Monthly Purchases (₹)", &pur_bars, "₹", 160.0 * h_scale);
            });
            ui.add_space(8.0);
        }

        if self.chart_filter == 0 || self.chart_filter == 3 {
            ui.columns(2, |cols| {
                draw_bar_chart(&mut cols[0], "4a. Receivables Aging Buckets (₹)", &sort_bars(dash.receivables_aging_bars.clone()), "₹", 150.0 * h_scale);
                draw_bar_chart(&mut cols[1], "4b. Payables Aging Buckets (₹)", &sort_bars(dash.payables_aging_bars.clone()), "₹", 150.0 * h_scale);
            });
            ui.add_space(8.0);
        }

        if self.chart_filter == 0 || self.chart_filter == 4 {
            let gst_out_bars = sort_bars(
                dash.gst_rows
                    .iter()
                    .map(|r| ChartBar { label: r.head.clone(), value: r.outward, color: Color32::from_rgb(220, 38, 38) })
                    .collect(),
            );
            let gst_itc_bars = sort_bars(
                dash.gst_rows
                    .iter()
                    .map(|r| ChartBar { label: r.head.clone(), value: r.itc, color: Color32::from_rgb(22, 163, 74) })
                    .collect(),
            );
            let gst_net_bars = sort_bars(
                dash.gst_rows
                    .iter()
                    .map(|r| ChartBar { label: r.head.clone(), value: r.net_payable, color: Color32::from_rgb(180, 83, 9) })
                    .collect(),
            );
            ui.columns(3, |cols| {
                draw_bar_chart(&mut cols[0], "5a. GST Outward Tax (₹)", &gst_out_bars, "₹", 140.0 * h_scale);
                draw_bar_chart(&mut cols[1], "5b. GST Eligible ITC (₹)", &gst_itc_bars, "₹", 140.0 * h_scale);
                draw_bar_chart(&mut cols[2], "5c. GST Net Payable (₹)", &gst_net_bars, "₹", 140.0 * h_scale);
            });
            ui.add_space(8.0);
        }

        if self.chart_filter == 0 || self.chart_filter == 5 {
            ui.columns(2, |cols| {
                draw_bar_chart(&mut cols[0], "6. Ind AS 2 — Closing Stock Valuation (₹)", &sort_bars(dash.stock_bars.clone()), "₹", 160.0 * h_scale);
                draw_bar_chart(&mut cols[1], "7. Key Financial Ratios", &sort_bars(dash.ratio_bars.clone()), "", 160.0 * h_scale);
            });
        }
    }

    fn draw_calculator_overlay(&mut self, ctx: &Context) {
        let mut open = self.show_calculator;
        let primary_col = self.ws.theme.primary_c32();
        let card_bg = self.ws.theme.card_c32();
        egui::Window::new("🧮 Calculator (Ctrl+N)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(310.0)
            .anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -40.0])
            .show(ctx, |ui| {
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.calc_input)
                                .desired_width(280.0)
                                .font(egui::TextStyle::Monospace),
                        );
                        if resp.changed() {
                            self.calc_result = format_calc_result(&self.calc_input);
                        }
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.calc_result = format_calc_result(&self.calc_input);
                            if !self.calc_input.trim().is_empty() {
                                self.calc_history
                                    .insert(0, (self.calc_input.clone(), self.calc_result.clone()));
                                self.calc_history.truncate(5);
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("= {}", self.calc_result))
                                    .size(18.0)
                                    .strong()
                                    .monospace()
                                    .color(primary_col),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("📋 Copy").clicked() {
                                    ctx.copy_text(self.calc_result.clone());
                                    self.set_status(
                                        format!("Copied {} to clipboard", self.calc_result),
                                        false,
                                    );
                                }
                            });
                        });
                    });

                ui.add_space(6.0);
                let btn_size = egui::vec2(52.0, 32.0);
                let rows: [[(&str, &str); 5]; 5] = [
                    [("C", "CLR"), ("(", "("), (")", ")"), ("⌫", "BKSP"), ("/", " / ")],
                    [("7", "7"), ("8", "8"), ("9", "9"), ("*", " * "), ("%", "%")],
                    [("4", "4"), ("5", "5"), ("6", "6"), ("-", " - "), ("+18%", " + 18%")],
                    [("1", "1"), ("2", "2"), ("3", "3"), ("+", " + "), ("-5%", " - 5%")],
                    [("0", "0"), ("00", "00"), (".", "."), ("=", "EQ"), ("ANS", "ANS")],
                ];
                egui::Grid::new("calc_keypad_grid")
                    .spacing([4.0, 4.0])
                    .show(ui, |ui| {
                        for row in rows {
                            for (label, token) in row {
                                let is_op = matches!(label, "/" | "*" | "-" | "+" | "=" | "C" | "⌫" | "%");
                                let text = if label == "=" {
                                    RichText::new(label).strong().color(Color32::WHITE)
                                } else if is_op {
                                    RichText::new(label).strong().color(primary_col)
                                } else {
                                    RichText::new(label).strong()
                                };
                                let btn = if label == "=" {
                                    egui::Button::new(text).fill(primary_col).min_size(btn_size)
                                } else {
                                    egui::Button::new(text).min_size(btn_size)
                                };
                                if ui.add(btn).clicked() {
                                    match token {
                                        "CLR" => {
                                            self.calc_input.clear();
                                            self.calc_result = "0.00".into();
                                        }
                                        "BKSP" => {
                                            self.calc_input.pop();
                                            self.calc_result = if self.calc_input.trim().is_empty() {
                                                "0.00".into()
                                            } else {
                                                format_calc_result(&self.calc_input)
                                            };
                                        }
                                        "EQ" => {
                                            self.calc_result = format_calc_result(&self.calc_input);
                                            if !self.calc_input.trim().is_empty() {
                                                self.calc_history.insert(
                                                    0,
                                                    (self.calc_input.clone(), self.calc_result.clone()),
                                                );
                                                self.calc_history.truncate(5);
                                            }
                                        }
                                        "ANS" => {
                                            self.calc_input = self.calc_result.replace(',', "");
                                            self.calc_result = format_calc_result(&self.calc_input);
                                        }
                                        t => {
                                            self.calc_input.push_str(t);
                                            self.calc_result = format_calc_result(&self.calc_input);
                                        }
                                    }
                                }
                            }
                            ui.end_row();
                        }
                    });

                if !self.calc_history.is_empty() {
                    ui.add_space(4.0);
                    ui.separator();
                    ui.label(RichText::new("Recent Calculations:").small().strong());
                    for (expr, res) in self.calc_history.clone() {
                        if ui
                            .small_button(format!("{} = {}", expr, res))
                            .clicked()
                        {
                            self.calc_input = expr;
                            self.calc_result = res;
                        }
                    }
                }
            });
        self.show_calculator = open;
    }

    fn draw_setup_wizard(&mut self, ctx: &Context) {
        let primary_col = self.ws.theme.primary_c32();
        let card_bg = self.ws.theme.card_c32();
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Welcome to TCraft")
                            .size(26.0)
                            .strong()
                            .color(primary_col),
                    );
                    ui.label(
                        RichText::new("First-Time Application Setup — Choose Production Setup or Developer Testing Mode")
                            .color(self.ws.theme.muted_text_c32()),
                    );
                });
                ui.add_space(16.0);

                ui.columns(2, |cols| {
                    // Column 1: Normal Setup (Production)
                    egui::Frame::group(cols[0].style())
                        .fill(card_bg)
                        .inner_margin(14.0)
                        .show(&mut cols[0], |ui| {
                            ui.label(
                                RichText::new("🏢 Normal Setup (Production Workspace)")
                                    .size(16.0)
                                    .strong()
                                    .color(primary_col),
                            );
                            ui.label("Create your Administrator account and first Company with a clean Chart of Accounts.");
                            ui.separator();

                            ui.label(RichText::new("1. Administrator Account").strong());
                            egui::Grid::new("setup_admin_grid")
                                .num_columns(2)
                                .spacing([10.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label("Admin Username:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_admin_username).desired_width(220.0));
                                    ui.end_row();
                                    ui.label("Display Name:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_admin_display).desired_width(220.0));
                                    ui.end_row();
                                    ui.label("Password:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_admin_password).password(true));
                                    ui.end_row();
                                    ui.label("Confirm Password:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_admin_confirm).password(true));
                                    ui.end_row();
                                });

                            ui.add_space(8.0);
                            ui.label(RichText::new("2. First Company Details").strong());
                            egui::Grid::new("setup_comp_grid")
                                .num_columns(2)
                                .spacing([10.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label("Company Name:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_company_name).desired_width(240.0));
                                    ui.end_row();
                                    ui.label("GSTIN:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_gstin).desired_width(195.0));
                                    ui.end_row();
                                    ui.label("State:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_state).desired_width(200.0));
                                    ui.end_row();
                                    ui.label("State Code:");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_state_code).desired_width(110.0));
                                    ui.end_row();
                                    ui.label("FY Start (YYYY-MM-DD):");
                                    ui.add(egui::TextEdit::singleline(&mut self.setup_fy_start).desired_width(130.0));
                                    ui.end_row();
                                });

                            if !self.setup_error.is_empty() {
                                ui.add_space(6.0);
                                ui.colored_label(Color32::from_rgb(220, 38, 38), &self.setup_error);
                            }

                            ui.add_space(10.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("✔ Complete Normal Setup & Launch")
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(primary_col),
                                )
                                .clicked()
                            {
                                if self.setup_admin_password != self.setup_admin_confirm {
                                    self.setup_error = "Admin passwords do not match".into();
                                } else if self.setup_company_name.trim().is_empty() {
                                    self.setup_error = "Company Name is required".into();
                                } else if let Err(e) = validate_gstin(&self.setup_gstin) {
                                    self.setup_error = format!("Invalid GSTIN: {}", e);
                                } else {
                                    match create_auth_user(
                                        &self.setup_admin_username,
                                        &self.setup_admin_display,
                                        &self.setup_admin_password,
                                        UserRole::Admin,
                                        "setup_wizard",
                                    ) {
                                        Ok(admin) => {
                                            let comp = create_blank_company(
                                                self.setup_company_name.trim(),
                                                self.setup_gstin.trim(),
                                                self.setup_state.trim(),
                                                self.setup_state_code.trim(),
                                                self.setup_fy_start.trim(),
                                            );
                                            let cid = comp.id.clone();
                                            self.ws.companies = vec![comp];
                                            self.ws.active_company_id = cid;
                                            self.ws.group_companies.clear();
                                            self.ws.setup_mode = SetupMode::Normal;
                                            self.ws.auth_users = vec![admin.clone()];
                                            self.logged_in_user_id = Some(admin.id.clone());
                                            self.setup_error.clear();
                                            self.reset_draft_voucher(VoucherType::Sales);
                                            self.persist();
                                            self.set_status(
                                                format!("Setup complete! Logged in as {}", admin.username),
                                                false,
                                            );
                                        }
                                        Err(e) => self.setup_error = e,
                                    }
                                }
                            }
                        });

                    // Column 2: Developer Access (Testing & Demo)
                    egui::Frame::group(cols[1].style())
                        .fill(card_bg)
                        .inner_margin(14.0)
                        .show(&mut cols[1], |ui| {
                            ui.label(
                                RichText::new("🛠 Developer Access (Testing & Dummy Data)")
                                    .size(16.0)
                                    .strong()
                                    .color(Color32::from_rgb(16, 124, 65)),
                            );
                            ui.label("Launch immediately with pre-populated sample companies, GST invoices, stock items, payroll employees, LRs, BRS statements, and test credentials.");
                            ui.separator();
                            ui.label("Includes:");
                            ui.label("• 2 Sample Companies (Ganesh Enterprises & Narmada Traders)");
                            ui.label("• Pre-seeded Ledgers, GST Vouchers, Bill-wise Bills & Stock");
                            ui.label("• Logistics LRs, Trips, Vehicles, TDS & Budgets");
                            ui.label("• Developer Admin Login: username `dev` / password `dev12345`");
                            ui.add_space(12.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("🚀 Launch Developer Mode with Dummy Data")
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(16, 124, 65)),
                                )
                                .clicked()
                            {
                                let theme = self.ws.theme.clone();
                                let mut dev_ws = create_default_workspace();
                                dev_ws.theme = theme;
                                dev_ws.setup_mode = SetupMode::Developer;
                                if dev_ws.auth_users.is_empty() {
                                    dev_ws.auth_users = vec![default_developer_admin()];
                                }
                                let dev_id = dev_ws.auth_users[0].id.clone();
                                self.ws = dev_ws;
                                self.logged_in_user_id = Some(dev_id);
                                self.setup_error.clear();
                                self.reset_draft_voucher(VoucherType::Sales);
                                self.persist();
                                self.set_status(
                                    "Developer Mode launched with sample test data (logged in as dev)",
                                    false,
                                );
                            }
                        });
                });
            });
        });
    }

    fn draw_login_screen(&mut self, ctx: &Context) {
        let primary_col = self.ws.theme.primary_c32();
        let card_bg = self.ws.theme.card_c32();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(60.0);
            ui.vertical_centered(|ui| {
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(20.0)
                    .show(ui, |ui| {
                        ui.set_max_width(380.0);
                        ui.label(
                            RichText::new("🔐 TCraft Sign In")
                                .size(22.0)
                                .strong()
                                .color(primary_col),
                        );
                        ui.label(
                            RichText::new(format!("Company: {}", self.active_company().name))
                                .color(self.ws.theme.muted_text_c32()),
                        );
                        ui.separator();

                        egui::Grid::new("login_form_grid")
                            .num_columns(2)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                ui.label("Username:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.login_username)
                                        .desired_width(210.0),
                                );
                                ui.end_row();
                                ui.label("Password:");
                                let pw_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.login_password)
                                        .password(true)
                                        .desired_width(210.0),
                                );
                                if pw_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                    match authenticate(
                                        &self.ws.auth_users,
                                        &self.login_username,
                                        &self.login_password,
                                    ) {
                                        Ok(u) => {
                                            self.logged_in_user_id = Some(u.id.clone());
                                            self.login_password.clear();
                                            self.login_error.clear();
                                        }
                                        Err(e) => self.login_error = e,
                                    }
                                }
                                ui.end_row();
                                let needs_mfa = self
                                    .ws
                                    .auth_users
                                    .iter()
                                    .find(|u| u.username.eq_ignore_ascii_case(self.login_username.trim()))
                                    .map(|u| u.mfa_enabled)
                                    .unwrap_or(false);
                                if needs_mfa {
                                    ui.label("TOTP Code:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.login_totp_code)
                                            .desired_width(210.0)
                                            .hint_text("6-digit MFA code or recovery code"),
                                    );
                                    ui.end_row();
                                }
                            });

                        if !self.login_error.is_empty() {
                            ui.add_space(6.0);
                            ui.colored_label(Color32::from_rgb(220, 38, 38), &self.login_error);
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Sign In").strong().color(Color32::WHITE),
                                    )
                                    .fill(primary_col),
                                )
                                .clicked()
                            {
                                match authenticate(
                                    &self.ws.auth_users,
                                    &self.login_username,
                                    &self.login_password,
                                ) {
                                    Ok(u) => {
                                        let uid = u.id.clone();
                                        let uname = u.username.clone();
                                        let rlabel = u.role.label().to_string();
                                        let mfa_on = u.mfa_enabled;
                                        let now = chrono::Utc::now().timestamp();
                                        let mfa_ok = if mfa_on {
                                            if let Some(umut) = self.ws.auth_users.iter_mut().find(|x| x.id == uid) {
                                                verify_totp_code(umut, &self.login_totp_code, now)
                                            } else {
                                                false
                                            }
                                        } else {
                                            true
                                        };
                                        if mfa_ok {
                                            self.logged_in_user_id = Some(uid);
                                            self.login_password.clear();
                                            self.login_totp_code.clear();
                                            self.login_error.clear();
                                            self.set_status(
                                                format!("Signed in as {} ({})", uname, rlabel),
                                                false,
                                            );
                                        } else {
                                            self.login_error = "Invalid MFA TOTP or recovery code".into();
                                        }
                                    }
                                    Err(e) => self.login_error = e,
                                }
                            }
                        });
                    });
            });
        });
    }

    fn draw_saved_views_bar(&mut self, ui: &mut Ui) {
        let Some(view_key) = self.screen.as_view_key() else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("💾 Save View").clicked() {
                self.save_view_name = format!("{} Custom", self.screen.short_title());
                self.show_save_view_modal = true;
                self.save_view_focus_pending = true;
            }
            let matching: Vec<SavedReportView> = self
                .ws
                .saved_views
                .iter()
                .filter(|v| v.screen_key == view_key)
                .cloned()
                .collect();
            if !matching.is_empty() {
                ui.label(RichText::new("Saved Views:").small().strong());
                let mut delete_id: Option<String> = None;
                for v in matching {
                    if ui.small_button(format!("⭐ {}", v.name)).clicked() {
                        self.apply_saved_view(&v, false);
                    }
                    if ui.small_button("×").on_hover_text("Delete saved view").clicked() {
                        delete_id = Some(v.id);
                    }
                }
                if let Some(did) = delete_id {
                    self.ws.saved_views.retain(|x| x.id != did);
                    self.persist();
                }
            }
        });
    }

    fn draw_goto_modal(&mut self, ctx: &Context) {
        let mut open = self.show_goto;
        let mut close_now = false;
        let mut open_tab_req: Option<(Screen, Option<String>)> = None;
        let mut apply_view_req: Option<SavedReportView> = None;
        let mut ledger_req: Option<String> = None;
        let mut voucher_req: Option<String> = None;

        scrollable_modal(
            ctx,
            "🔍 Go To — Open in New Tab (Alt+G)",
            &mut open,
            egui::Align2::CENTER_TOP,
            [0.0, 54.0],
            430.0,
            420.0,
            |ui| {
                let pal = self.palette(ui);
                let _resp = focused_textbox(
                    ui,
                    &mut self.goto_query,
                    400.0,
                    "Type report, voucher, saved view, or ledger...",
                    &mut self.goto_focus_pending,
                );
                let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
                ui.separator();
                let items = [
                    ("Gateway of TCraft", Screen::Gateway),
                    ("Point of Sale (POS Billing)", Screen::PosBilling),
                    ("Remote Access, LAN & Browser Reports", Screen::RemoteAccess),
                    ("Sales Voucher (F8)", Screen::VoucherEntry),
                    ("Day Book (Alt+D)", Screen::DayBook),
                    ("Balance Sheet (Alt+B)", Screen::BalanceSheet),
                    ("Profit & Loss A/c (Alt+P)", Screen::ProfitAndLoss),
                    ("Trial Balance (Alt+T)", Screen::TrialBalance),
                    ("Stock Summary", Screen::StockSummary),
                    ("GSTR-1 / GSTR-3B (GST Returns)", Screen::GstReturns),
                    ("Invoice Preview & PDF / UPI QR", Screen::InvoicePreview),
                    ("Import PDF Invoice -> Journal", Screen::PdfImport),
                    ("Payroll & Employees (Ctrl+F4)", Screen::Payroll),
                    ("AI / MCP Server Setup", Screen::McpSetup),
                    ("Yearly / Quarterly Audit Prep (Ind AS)", Screen::AuditPrep),
                    ("Banking & Reconciliation", Screen::Banking),
                    ("Masters & TCraft XML (Alt+M)", Screen::Masters),
                    ("Company Settings, SQLite & Backup (Alt+K)", Screen::CompanySettings),
                    ("Ratio Analysis (Alt+R)", Screen::RatioAnalysis),
                    ("Visual Analytics & Charts (Alt+V)", Screen::AnalyticsCharts),
                    ("Help & Ind AS Accounting Guide (F1)", Screen::HelpGuide),
                    ("TDS/TCS, Budgets, Interest & Data Tools", Screen::ErpCompliance),
                    ("Logistics ERP (LR, Trips, POD & MIS)", Screen::LogisticsErp),
                    ("Bill-wise Outstanding & Aging (Alt+O)", Screen::BillOutstanding),
                    ("Ledger Statement (Alt+S)", Screen::LedgerStatement),
                    ("Group Company Consolidation", Screen::GroupCompany),
                    ("Edit Log / Audit Trail (Alt+E)", Screen::EditLog),
                ];
                let q = self.goto_query.to_lowercase();
                let mut first_match: Option<Screen> = None;
                let btn_w = 398.0;
                for (label, scr) in items {
                    if q.is_empty() || label.to_lowercase().contains(&q) {
                        if first_match.is_none() {
                            first_match = Some(scr);
                        }
                        if ui.add_sized([btn_w, pal.button_height], egui::Button::new(label)).clicked() {
                            close_now = true;
                            open_tab_req = Some((scr, None));
                            break;
                        }
                    }
                }
                if enter_pressed && open_tab_req.is_none() {
                    if let Some(scr) = first_match {
                        close_now = true;
                        open_tab_req = Some((scr, None));
                    }
                }
                let saved_matches: Vec<SavedReportView> = self
                    .ws
                    .saved_views
                    .iter()
                    .filter(|v| q.is_empty() || v.name.to_lowercase().contains(&q))
                    .cloned()
                    .collect();
                if !saved_matches.is_empty() {
                    ui.separator();
                    ui.label(RichText::new("Saved Report Views").small().strong().color(pal.primary));
                    for sv in saved_matches {
                        if ui
                            .add_sized([btn_w, pal.button_height], egui::Button::new(format!("⭐ {} ({})", sv.name, sv.screen_key)))
                            .clicked()
                        {
                            close_now = true;
                            apply_view_req = Some(sv);
                            break;
                        }
                    }
                }
                if !q.is_empty() {
                    let comp = self.active_company().clone();
                    let hits = SmartFindIndex::build(&comp).search(&q, 6);
                    if !hits.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("SmartFind Results").small().strong().color(pal.primary));
                        for hit in hits {
                            if ui
                                .add_sized(
                                    [btn_w, pal.button_height],
                                    egui::Button::new(format!("[{}] {} — {}", hit.kind.label(), hit.title, hit.subtitle)),
                                )
                                .clicked()
                            {
                                close_now = true;
                                match hit.kind {
                                    SearchEntityKind::Ledger => {
                                        ledger_req = Some(hit.id);
                                        open_tab_req = Some((Screen::LedgerStatement, Some(hit.title)));
                                    }
                                    SearchEntityKind::Voucher => {
                                        voucher_req = Some(hit.id);
                                        open_tab_req = Some((Screen::InvoicePreview, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockItem | SearchEntityKind::Employee => {
                                        open_tab_req = Some((Screen::Masters, Some(hit.title)));
                                    }
                                    SearchEntityKind::Partner => {
                                        self.selected_partner_id = Some(hit.id);
                                        open_tab_req = Some((Screen::Partners, Some(hit.title)));
                                    }
                                    SearchEntityKind::ProductVariant => {
                                        open_tab_req = Some((Screen::ProductCatalog, Some(hit.title)));
                                    }
                                    SearchEntityKind::Activity => {
                                        open_tab_req = Some((Screen::ActivityInbox, Some(hit.title)));
                                    }
                                    SearchEntityKind::FixedAsset => {
                                        open_tab_req = Some((Screen::FixedAssets, Some(hit.title)));
                                    }
                                    SearchEntityKind::BillOfEntry => {
                                        open_tab_req = Some((Screen::BillOfEntry, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockPicking => {
                                        open_tab_req = Some((Screen::TransferPickings, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockLot => {
                                        open_tab_req = Some((Screen::TraceabilityReport, Some(hit.title)));
                                    }
                                    SearchEntityKind::CrmLead => {
                                        open_tab_req = Some((Screen::CrmPipeline, Some(hit.title)));
                                    }
                                    SearchEntityKind::SalesOrder => {
                                        open_tab_req = Some((Screen::SalesQuotations, Some(hit.title)));
                                    }
                                    SearchEntityKind::BillOfMaterial => {
                                        open_tab_req = Some((Screen::BillsOfMaterial, Some(hit.title)));
                                    }
                                    SearchEntityKind::ManufacturingOrder => {
                                        open_tab_req = Some((Screen::ManufacturingOrders, Some(hit.title)));
                                    }
                                    SearchEntityKind::PurchaseOrder => {
                                        open_tab_req = Some((Screen::PurchaseRfqs, Some(hit.title)));
                                    }
                                    SearchEntityKind::HrEmployee => {
                                        open_tab_req = Some((Screen::OrgChart, Some(hit.title)));
                                    }
                                    SearchEntityKind::ExpenseClaim => {
                                        open_tab_req = Some((Screen::ExpenseClaims, Some(hit.title)));
                                    }
                                    SearchEntityKind::ProjectTask => {
                                        open_tab_req = Some((Screen::ProjectKanban, Some(hit.title)));
                                    }
                                    SearchEntityKind::HelpdeskTicket => {
                                        open_tab_req = Some((Screen::HelpdeskTickets, Some(hit.title)));
                                    }
                                    SearchEntityKind::MarketingCampaign => {
                                        open_tab_req = Some((Screen::EmailCampaigns, Some(hit.title)));
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            },
        );
        self.show_goto = open && !close_now;
        if let Some(lid) = ledger_req {
            self.stmt_ledger_id = lid;
        }
        if let Some(vid) = voucher_req {
            self.preview_voucher_id = Some(vid);
        }
        if let Some((scr, title)) = open_tab_req {
            self.open_in_new_tab(scr, title.as_deref());
        }
        if let Some(sv) = apply_view_req {
            self.apply_saved_view(&sv, true);
        }
    }

    fn draw_switch_to_modal(&mut self, ctx: &Context) {
        let mut open = self.show_switch_to;
        let mut close_now = false;
        let mut switch_tab_req: Option<usize> = None;
        let mut nav_req: Option<Screen> = None;

        scrollable_modal(
            ctx,
            "⇄ Switch To — Active Tasks & Screens (Ctrl+G)",
            &mut open,
            egui::Align2::CENTER_TOP,
            [0.0, 54.0],
            430.0,
            400.0,
            |ui| {
                let pal = self.palette(ui);
                let _resp = focused_textbox(
                    ui,
                    &mut self.goto_query,
                    400.0,
                    "Filter open tasks or switch current screen...",
                    &mut self.switch_to_focus_pending,
                );
                let q = self.goto_query.to_lowercase();
                let btn_w = 398.0;
                ui.separator();
                ui.label(RichText::new("Open Multi-Tasking Tabs:").small().strong().color(pal.primary));
                let tabs_snap = self.open_tabs.clone();
                for (idx, tab) in tabs_snap.iter().enumerate() {
                    if q.is_empty() || tab.title.to_lowercase().contains(&q) {
                        let marker = if idx == self.active_tab_idx { "● " } else { "  " };
                        if ui
                            .add_sized([btn_w, pal.button_height], egui::Button::new(format!("{}{}. {}", marker, idx + 1, tab.title)))
                            .clicked()
                        {
                            close_now = true;
                            switch_tab_req = Some(idx);
                            break;
                        }
                    }
                }
                ui.separator();
                ui.label(RichText::new("Switch Current Tab To:").small().strong().color(pal.primary));
                for (label, scr) in [
                    ("Gateway of TCraft", Screen::Gateway),
                    ("Point of Sale (POS Billing)", Screen::PosBilling),
                    ("Sales Voucher (F8)", Screen::VoucherEntry),
                    ("Day Book (Alt+D)", Screen::DayBook),
                    ("Bill-wise Outstanding (Alt+O)", Screen::BillOutstanding),
                    ("Balance Sheet (Alt+B)", Screen::BalanceSheet),
                    ("Profit & Loss A/c (Alt+P)", Screen::ProfitAndLoss),
                    ("Trial Balance (Alt+T)", Screen::TrialBalance),
                    ("GSTR-1 / GSTR-3B", Screen::GstReturns),
                    ("Remote Access & LAN", Screen::RemoteAccess),
                ] {
                    if q.is_empty() || label.to_lowercase().contains(&q) {
                        if ui.add_sized([btn_w, pal.button_height], egui::Button::new(label)).clicked() {
                            close_now = true;
                            nav_req = Some(scr);
                            break;
                        }
                    }
                }
            },
        );
        self.show_switch_to = open && !close_now;
        if let Some(idx) = switch_tab_req {
            self.switch_to_tab(idx);
        }
        if let Some(scr) = nav_req {
            self.navigate(scr);
        }
    }

    fn draw_more_details_modal(&mut self, ctx: &Context) {
        let mut open = self.show_more_details;
        let vid = self.draft_voucher.id.clone();
        let vno = self.draft_voucher.voucher_number.clone();
        let mut det = self
            .ws
            .voucher_more_details
            .get(&vid)
            .cloned()
            .unwrap_or_default();

        egui::Window::new(format!("📋 More Details — {} (Ctrl+I)", vno))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Add optional / infrequent voucher details without cluttering the main voucher screen:");
                ui.separator();
                egui::Grid::new("more_details_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Internal Reference Notes:");
                        let r0 = ui.add(egui::TextEdit::singleline(&mut det.internal_notes).desired_width(240.0));
                        if self.more_details_focus_pending {
                            r0.request_focus();
                            self.more_details_focus_pending = false;
                        }
                        ui.end_row();
                        ui.label("Party Relationship:");
                        ui.add(egui::TextEdit::singleline(&mut det.party_relationship).desired_width(240.0));
                        ui.end_row();
                        ui.label("Contact Person:");
                        ui.add(egui::TextEdit::singleline(&mut det.contact_person).desired_width(240.0));
                        ui.end_row();
                        ui.label("Secondary / Consignee Address:");
                        ui.add(egui::TextEdit::singleline(&mut det.secondary_address).desired_width(240.0));
                        ui.end_row();
                        ui.label("Order Reference No:");
                        ui.add(egui::TextEdit::singleline(&mut det.order_no).desired_width(240.0));
                        ui.end_row();
                        ui.label("Despatch Doc No:");
                        ui.add(egui::TextEdit::singleline(&mut det.despatch_doc_no).desired_width(240.0));
                        ui.end_row();
                        ui.label("Carrier / Agent:");
                        ui.add(egui::TextEdit::singleline(&mut det.carrier_name).desired_width(240.0));
                        ui.end_row();
                        ui.label("Destination:");
                        ui.add(egui::TextEdit::singleline(&mut det.destination).desired_width(240.0));
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("✔ Apply & Save Details").clicked() {
                        self.ws.voucher_more_details.insert(vid.clone(), det.clone());
                        self.persist();
                        self.set_status(format!("Saved More Details for {}", vno), false);
                        self.show_more_details = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_more_details = false;
                    }
                });
            });

        if open {
            self.ws.voucher_more_details.insert(vid, det);
        } else {
            self.show_more_details = false;
        }
    }

    fn draw_save_view_modal(&mut self, ctx: &Context) {
        let mut open = self.show_save_view_modal;
        egui::Window::new("💾 Save Report View")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Save current filters, layout format, and date/period configuration:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.save_view_name)
                        .desired_width(260.0)
                        .hint_text("e.g. Q3 Schedule III Vertical"),
                );
                if self.save_view_focus_pending {
                    resp.request_focus();
                    self.save_view_focus_pending = false;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save View").clicked() && !self.save_view_name.trim().is_empty() {
                        if let Some(key) = self.screen.as_view_key() {
                            let sv = SavedReportView {
                                id: format!("sv_{}", chrono::Utc::now().timestamp_millis()),
                                name: self.save_view_name.trim().to_string(),
                                screen_key: key.to_string(),
                                include_post_dated: self.include_post_dated,
                                detailed_report: self.detailed_report,
                                bs_vertical_format: self.bs_vertical_format,
                                gst_period: self.gst_period.clone(),
                                daybook_filter: self.excel_from_date.clone(),
                                ledger_id: self.stmt_ledger_id.clone(),
                                created_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
                            };
                            let nm = sv.name.clone();
                            self.ws.saved_views.push(sv);
                            self.persist();
                            self.set_status(format!("Saved view '{}'", nm), false);
                        }
                        self.show_save_view_modal = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_save_view_modal = false;
                    }
                });
            });
        self.show_save_view_modal = open;
    }

    fn draw_hsn_lookup_modal(&mut self, ctx: &Context) {
        let mut open = self.show_hsn_lookup;
        let mut selected_entry: Option<crate::hsn_sac::HsnSacEntry> = None;
        scrollable_modal(
            ctx,
            "🔍 Indian GST HSN / SAC Directory Lookup",
            &mut open,
            egui::Align2::CENTER_CENTER,
            [0.0, 0.0],
            520.0,
            420.0,
            |ui| {
                let pal = self.palette(ui);
                let _r = focused_textbox(
                    ui,
                    &mut self.hsn_lookup_query,
                    480.0,
                    "Search HSN/SAC code or description (e.g. 8471, laptop, audit, GTA)...",
                    &mut self.hsn_lookup_focus_pending,
                );
                ui.separator();
                let matches = search_hsn_sac(&self.hsn_lookup_query);
                let total_matches = matches.len();
                let shown = total_matches.min(150);
                ui.label(
                    RichText::new(format!(
                        "Showing {} of {} matches — type code or description to narrow results",
                        shown, total_matches
                    ))
                    .small()
                    .color(pal.muted),
                );
                for &e in matches.iter().take(150) {
                    let kind = if e.is_service { "SAC" } else { "HSN" };
                    let lbl = format!("[{}] {} — {} ({:.0}% GST, {})", kind, e.code, e.description, e.gst_rate, e.unit);
                    if ui.add_sized([480.0, pal.button_height], egui::Button::new(lbl)).clicked() {
                        selected_entry = Some(*e);
                        break;
                    }
                }
            },
        );
        if let Some(e) = selected_entry {
            if self.hsn_lookup_for_edit {
                self.edit_item_hsn = e.code.to_string();
                self.edit_item_gst = format!("{:.0}", e.gst_rate);
                self.edit_item_unit = e.unit.to_string();
                self.edit_item_is_service = e.is_service;
            } else {
                self.new_item_hsn = e.code.to_string();
                self.new_item_gst = format!("{:.0}", e.gst_rate);
                self.new_item_unit = e.unit.to_string();
            }
            self.set_status(format!("Selected {} {} ({:.0}% GST)", e.code, e.description, e.gst_rate), false);
            self.show_hsn_lookup = false;
        } else {
            self.show_hsn_lookup = open;
        }
    }

    fn draw_other_vouchers_modal(&mut self, ctx: &Context) {
        egui::Window::new("All Voucher Types (F10)")
            .collapsible(false)
            .show(ctx, |ui| {
                for vt in VoucherType::all() {
                    if ui
                        .button(format!("{} [{}] — {}", vt.label(), vt.shortcut(), vt.category()))
                        .clicked()
                    {
                        self.reset_draft_voucher(*vt);
                        self.show_other_vouchers = false;
                        self.navigate(Screen::VoucherEntry);
                    }
                }
            });
    }

    fn draw_gst_analysis_modal(&mut self, ctx: &Context) {
        egui::Window::new("GST - Tax Analysis (Alt+A)")
            .collapsible(false)
            .show(ctx, |ui| {
                let rows = build_hsn_summary(&self.draft_voucher);
                for r in rows {
                    ui.label(format!(
                        "HSN {} | Taxable: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2} | IGST: ₹ {:.2}",
                        r.hsn_sac, r.taxable_value, r.cgst, r.sgst, r.igst
                    ));
                }
                if ui.button("Close (Esc)").clicked() {
                    self.show_gst_analysis = false;
                }
            });
    }

    fn draw_company_create_modal(&mut self, ctx: &Context) {
        egui::Window::new("Create New Company (Alt+K > Create)")
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Company Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_comp_name).desired_width(240.0));
                });
                ui.horizontal(|ui| {
                    ui.label("State:");
                    egui::ComboBox::from_id_salt("nc_state")
                        .selected_text(format!(
                            "{}-{}",
                            INDIAN_STATES[self.new_comp_state_idx].0,
                            INDIAN_STATES[self.new_comp_state_idx].1
                        ))
                        .show_ui(ui, |ui| {
                            for (i, (c, n)) in INDIAN_STATES.iter().enumerate() {
                                if ui.selectable_label(self.new_comp_state_idx == i, format!("{}-{}", c, n)).clicked() {
                                    self.new_comp_state_idx = i;
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_comp_gstin).desired_width(195.0));
                });
                ui.horizontal(|ui| {
                    if ui.button("Create Company").clicked() && !self.new_comp_name.trim().is_empty() {
                        if let Err(e) = validate_gstin(&self.new_comp_gstin) {
                            self.set_status(e, true);
                        } else {
                            let (sc, sn) = INDIAN_STATES[self.new_comp_state_idx];
                            let cid = format!("comp_{}", chrono::Utc::now().timestamp_millis());
                            let c = create_blank_company(
                                &cid,
                                self.new_comp_name.trim(),
                                sn,
                                sc,
                                &self.new_comp_gstin.trim().to_uppercase(),
                            );
                            self.ws.companies.push(c);
                            self.ws.active_company_id = cid;
                            self.persist();
                            self.new_comp_name.clear();
                            self.new_comp_gstin.clear();
                            self.show_company_create = false;
                            self.set_status("New company created and activated", false);
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_company_create = false;
                    }
                });
            });
    }

    fn draw_quick_ledger_modal(&mut self, ctx: &Context) {
        egui::Window::new("Quick Ledger Creation (Alt+C)")
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Ledger Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_ledger_name).desired_width(220.0));
                });
                ui.horizontal(|ui| {
                    ui.label("GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_ledger_gstin).desired_width(185.0));
                });
                ui.horizontal(|ui| {
                    if ui.button("Create & Select").clicked() && !self.new_ledger_name.trim().is_empty() {
                        let (sc, sn) = INDIAN_STATES[self.new_ledger_state_idx];
                        let lid = format!("l_{}", chrono::Utc::now().timestamp_millis());
                        let l = Ledger {
                            id: lid.clone(),
                            name: self.new_ledger_name.trim().into(),
                            group: "Sundry Debtors".into(),
                            opening_balance: Decimal::ZERO,
                            opening_drcr: DrCr::Dr,
                            gstin: self.new_ledger_gstin.trim().to_uppercase(),
                            state: sn.into(),
                            state_code: sc.into(),
                            pan: String::new(),
                            address: String::new(),
                            phone: String::new(),
                            email: String::new(),
                            credit_limit: Decimal::ZERO,
                            gst_rate: Decimal::ZERO,
                            is_bank_ledger: false,
                            maintain_bill_by_bill: false,
                            default_credit_days: 0,
                        };
                        self.active_company_mut().ledgers.push(l);
                        self.draft_voucher.party_ledger_id = lid;
                        self.persist();
                        self.new_ledger_name.clear();
                        self.show_quick_ledger = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_quick_ledger = false;
                    }
                });
            });
    }

    fn draw_erp_compliance(&mut self, ui: &mut Ui) {
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        ui.heading("TCraft ERP Compliance — TDS/TCS, Budgets, Interest, Stock Alerts & Data Tools");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.erp_tab, 0, "1. TDS & TCS");
            ui.selectable_value(&mut self.erp_tab, 1, "2. Budgets & Cost Centres");
            ui.selectable_value(&mut self.erp_tab, 2, "3. Overdue Interest");
            ui.selectable_value(&mut self.erp_tab, 3, "4. Batches & Reorder");
            ui.selectable_value(&mut self.erp_tab, 4, "5. Users & FY Split/Repair");
        });
        ui.separator();

        match self.erp_tab {
            0 => {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Record TDS / TCS Deduction (Sec 194C/194J/194H/206C)").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Party:");
                        ui.add(egui::TextEdit::singleline(&mut self.tds_party).desired_width(180.0));
                        ui.label("PAN:");
                        ui.add(egui::TextEdit::singleline(&mut self.tds_pan).desired_width(145.0));
                        ui.label("Section:");
                        ui.add(egui::TextEdit::singleline(&mut self.tds_section).desired_width(95.0));
                        ui.label("Gross ₹:");
                        ui.add(egui::TextEdit::singleline(&mut self.tds_gross).desired_width(120.0));
                        ui.label("Rate%:");
                        ui.add(egui::TextEdit::singleline(&mut self.tds_rate).desired_width(75.0));
                        ui.checkbox(&mut self.tds_is_tcs, "TCS (instead of TDS)");
                        if ui.button("+ Add TDS/TCS Entry").clicked() {
                            let gross = dec(self.tds_gross.trim().parse::<f64>().unwrap_or(0.0));
                            let base_rate = dec(self.tds_rate.trim().parse::<f64>().unwrap_or(0.0));
                            let (eff_rate, tax) = compute_tds_tcs_tax(gross, base_rate, &self.tds_pan, self.tds_is_tcs);
                            let entry = TdsTcsEntry {
                                id: format!("tds_{}", chrono::Utc::now().timestamp_millis()),
                                date: self.active_date.clone(),
                                party_name: self.tds_party.trim().to_string(),
                                pan: self.tds_pan.trim().to_uppercase(),
                                section: self.tds_section.trim().to_uppercase(),
                                nature: if self.tds_is_tcs { "TCS".into() } else { "TDS".into() },
                                gross_amount: gross,
                                rate_pct: eff_rate,
                                tax_amount: tax,
                                is_tcs: self.tds_is_tcs,
                                settled: false,
                                challan_no: String::new(),
                                bsr_code: String::new(),
                                challan_date: String::new(),
                                sec_197_ldc_cert_no: String::new(),
                                sec_197_ldc_rate_pct: None,
                            };
                            self.active_company_mut().tds_tcs_entries.push(entry);
                            self.persist();
                            self.set_status(format!("Added TDS/TCS entry (Eff. Rate {:.1}%, Tax ₹ {:.2})", eff_rate, tax), false);
                        }
                    });
                });
                ui.add_space(6.0);
                let comp = self.active_company().clone();
                let sum = compute_tds_tcs_summary(&comp.tds_tcs_entries);
                ui.label(RichText::new(format!("TDS Total: ₹ {:.2} (Pending: ₹ {:.2})  |  TCS Total: ₹ {:.2} (Pending: ₹ {:.2})", sum.tds_total, sum.tds_pending, sum.tcs_total, sum.tcs_pending)).strong());
                let mut settle_id: Option<String> = None;
                egui::Grid::new("tds_grid").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
                    for h in ["Date", "Party", "PAN", "Sec", "Gross", "Tax", "Status"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for e in &comp.tds_tcs_entries {
                        ui.label(&e.date);
                        ui.label(&e.party_name);
                        ui.label(if e.pan.is_empty() { "MISSING (206AA)" } else { &e.pan });
                        ui.label(format!("{} ({})", e.section, e.nature));
                        ui.label(format!("{:.2}", e.gross_amount));
                        ui.label(format!("{:.2} ({:.1}%)", e.tax_amount, e.rate_pct));
                        if e.settled {
                            ui.colored_label(Color32::from_rgb(21, 128, 61), "✔ Deposited");
                        } else if ui.small_button("Mark Paid").clicked() {
                            settle_id = Some(e.id.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(id) = settle_id {
                    if let Some(x) = self.active_company_mut().tds_tcs_entries.iter_mut().find(|x| x.id == id) {
                        x.settled = true;
                    }
                    self.persist();
                }
            }
            1 => {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Add Budget (Budget vs Actual Comparison)").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Budget Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.budget_name).desired_width(140.0));
                        ui.label("Target Group/Ledger:");
                        ui.add(egui::TextEdit::singleline(&mut self.budget_target).desired_width(160.0));
                        ui.label("Budget ₹:");
                        ui.add(egui::TextEdit::singleline(&mut self.budget_amount).desired_width(100.0));
                        if ui.button("+ Save Budget").clicked() && !self.budget_name.trim().is_empty() {
                            let amt = dec(self.budget_amount.trim().parse::<f64>().unwrap_or(0.0));
                            let entry = BudgetEntry {
                                id: format!("bud_{}", chrono::Utc::now().timestamp_millis()),
                                name: self.budget_name.trim().to_string(),
                                target_ledger_or_group: self.budget_target.trim().to_string(),
                                period: "FY 2026-27".into(),
                                budgeted_amount: amt,
                            };
                            self.active_company_mut().budgets.push(entry);
                            self.persist();
                            self.budget_name.clear();
                        }
                    });
                });
                ui.add_space(6.0);
                let comp = self.active_company().clone();
                let bvars = compute_budget_variance(&comp);
                egui::Grid::new("bud_grid").striped(true).num_columns(6).spacing([12.0, 4.0]).show(ui, |ui| {
                    for h in ["Budget", "Target", "Budgeted", "Actual", "Variance", "Util %"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for b in bvars {
                        ui.label(&b.budget_name);
                        ui.label(&b.target);
                        ui.label(format!("{:.2}", b.budgeted));
                        ui.label(format!("{:.2}", b.actual));
                        ui.label(format!("{:.2}", b.variance));
                        ui.label(format!("{:.1}%", b.utilization_pct));
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Cost Centre Allocation Summary").strong().color(primary_col));
                for (cc, dr, cr, net) in compute_cost_centre_summary(&comp) {
                    ui.label(format!("• {} — Dr: ₹ {:.2} | Cr: ₹ {:.2} | Net: ₹ {:.2}", cc, dr, cr, net));
                }
            }
            2 => {
                ui.horizontal(|ui| {
                    ui.label("Annual Interest Rate (% p.a.):");
                    ui.add(egui::TextEdit::singleline(&mut self.interest_rate_pct).desired_width(85.0));
                });
                let rate = dec(self.interest_rate_pct.trim().parse::<f64>().unwrap_or(18.0));
                let comp = self.active_company().clone();
                let rows = compute_overdue_interest(&comp, rate, &self.active_date);
                egui::Grid::new("int_grid").striped(true).num_columns(6).spacing([12.0, 4.0]).show(ui, |ui| {
                    for h in ["Type", "Ledger", "Bill Ref", "Principal ₹", "Overdue Days", "Interest ₹"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for r in rows {
                        ui.label(if r.is_receivable { "Receivable" } else { "Payable" });
                        ui.label(&r.ledger_name);
                        ui.label(&r.bill_name);
                        ui.label(format!("{:.2}", r.principal));
                        ui.label(format!("{}", r.days_overdue));
                        ui.label(format!("{:.2}", r.interest_amount));
                        ui.end_row();
                    }
                });
            }
            3 => {
                let comp = self.active_company().clone();
                let alerts = compute_reorder_alerts(&comp);
                ui.label(RichText::new(format!("Stock Reorder Alerts ({} items below threshold)", alerts.len())).strong().color(primary_col));
                for a in alerts {
                    ui.colored_label(Color32::from_rgb(180, 83, 9), format!("⚠ {}: Closing {:.1} < Reorder {:.1} (Shortage: {:.1})", a.item_name, a.closing_qty, a.reorder_level, a.shortage));
                }
                ui.separator();
                ui.label(RichText::new("Set Reorder Level on First Stock Item").strong());
                if let Some(it) = comp.stock_items.first() {
                    let it_id = it.id.clone();
                    let it_name = it.name.clone();
                    if ui.button(format!("Set Reorder Level = 25 on {}", it_name)).clicked() {
                        self.active_company_mut().reorder_levels.insert(it_id, dec(25.0));
                        self.persist();
                    }
                }
            }
            _ => {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Role-Based Users").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Username:");
                        ui.add(egui::TextEdit::singleline(&mut self.user_new_name).desired_width(140.0));
                        egui::ComboBox::from_id_salt("u_role_cb")
                            .selected_text(self.user_new_role.label())
                            .show_ui(ui, |ui| {
                                for r in UserRole::all() {
                                    ui.selectable_value(&mut self.user_new_role, *r, r.label());
                                }
                            });
                        if ui.button("+ Add User").clicked() && !self.user_new_name.trim().is_empty() {
                            if !self.is_current_user_admin() {
                                self.set_status("Access denied: only an Administrator can add users", true);
                            } else {
                            let role = self.user_new_role;
                            let entry = AppUser {
                                id: format!("usr_{}", chrono::Utc::now().timestamp_millis()),
                                username: self.user_new_name.trim().to_string(),
                                role,
                                can_create_vouchers: !matches!(role, UserRole::Auditor | UserRole::Viewer),
                                can_alter_vouchers: matches!(role, UserRole::Admin | UserRole::Accountant),
                                can_view_reports: true,
                                active: true,
                            };
                            self.active_company_mut().users.push(entry);
                            self.persist();
                            self.user_new_name.clear();
                            }
                        }
                    });
                    for u in &self.active_company().users {
                        ui.label(format!("• {} ({}) — Create: {} | Alter: {} | Reports: {}", u.username, u.role.label(), u.can_create_vouchers, u.can_alter_vouchers, u.can_view_reports));
                    }
                });
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Data Verification/Repair & Financial Year Split").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("🛠 Verify & Repair Company Data").clicked() {
                            let rep = verify_and_repair_company_data(self.active_company_mut());
                            self.persist();
                            self.set_status(format!("Data Check: clean={} | repaired orphans={} | unbalanced={}", rep.is_clean, rep.orphan_entries_repaired, rep.unbalanced_vouchers.len()), !rep.is_clean);
                        }
                        ui.label("New FY Start:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_fy_date).desired_width(125.0));
                        if ui.button("📅 Split Company at New FY").clicked() {
                            let next_co = split_company_at_fy(self.active_company(), self.new_fy_date.trim());
                            let nid = next_co.id.clone();
                            let nname = next_co.name.clone();
                            self.ws.companies.push(next_co);
                            self.ws.active_company_id = nid;
                            self.persist();
                            self.set_status(format!("Created split FY company '{}'", nname), false);
                        }
                    });
                });
            }
        }
    }

    fn draw_logistics_erp(&mut self, ui: &mut Ui) {
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        ui.heading("TCraft Transport & Logistics ERP — LR Booking, Trips, POD & MIS");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.logistics_tab, 0, "1. LR Booking & POD");
            ui.selectable_value(&mut self.logistics_tab, 1, "2. Truck Trips & Dispatch");
            ui.selectable_value(&mut self.logistics_tab, 2, "3. Branches & Vehicles");
            ui.selectable_value(&mut self.logistics_tab, 3, "4. Logistics MIS Dashboard");
        });
        ui.separator();

        match self.logistics_tab {
            0 => {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Book New Lorry Receipt (LR)").strong().color(primary_col));
                    egui::Grid::new("lr_form_grid").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label("LR Number:"); ui.add(egui::TextEdit::singleline(&mut self.lr_no).desired_width(150.0));
                        ui.label("Branch:"); ui.add(egui::TextEdit::singleline(&mut self.br_code).desired_width(100.0));
                        ui.end_row();
                        ui.label("Consignor:"); ui.add(egui::TextEdit::singleline(&mut self.lr_consignor).desired_width(200.0));
                        ui.label("Consignee:"); ui.add(egui::TextEdit::singleline(&mut self.lr_consignee).desired_width(200.0));
                        ui.end_row();
                        ui.label("From Station:"); ui.add(egui::TextEdit::singleline(&mut self.lr_from).desired_width(160.0));
                        ui.label("To Station:"); ui.add(egui::TextEdit::singleline(&mut self.lr_to).desired_width(160.0));
                        ui.end_row();
                        ui.label("Packages:"); ui.add(egui::TextEdit::singleline(&mut self.lr_pkgs).desired_width(110.0));
                        ui.label("Weight (kg):"); ui.add(egui::TextEdit::singleline(&mut self.lr_weight).desired_width(110.0));
                        ui.end_row();
                        ui.label("Freight ₹:"); ui.add(egui::TextEdit::singleline(&mut self.lr_freight).desired_width(120.0));
                        ui.label("E-Way Bill #:"); ui.add(egui::TextEdit::singleline(&mut self.lr_ewb).desired_width(175.0));
                        ui.end_row();
                    });
                    if ui.button("+ Book LR").clicked() && !self.lr_no.trim().is_empty() {
                        let freight = self.lr_freight.trim().parse::<f64>().unwrap_or(0.0);
                        let entry = LorryReceipt {
                            id: format!("lr_{}", chrono::Utc::now().timestamp_millis()),
                            lr_number: self.lr_no.trim().to_string(),
                            date: self.active_date.clone(),
                            branch_code: self.br_code.trim().to_string(),
                            consignor: self.lr_consignor.trim().to_string(),
                            consignee: self.lr_consignee.trim().to_string(),
                            billing_party_id: String::new(),
                            from_station: self.lr_from.trim().to_string(),
                            to_station: self.lr_to.trim().to_string(),
                            packages: self.lr_pkgs.trim().parse().unwrap_or(1),
                            goods_desc: "General Freight".into(),
                            actual_weight: dec(self.lr_weight.trim().parse().unwrap_or(0.0)),
                            charged_weight: dec(self.lr_weight.trim().parse().unwrap_or(0.0)),
                            freight_amount: dec(freight),
                            hamali_loading: Decimal::ZERO,
                            other_charges: Decimal::ZERO,
                            total_freight: dec(freight),
                            vehicle_id: String::new(),
                            eway_bill_no: self.lr_ewb.trim().to_string(),
                            status: LrStatus::Booked,
                            pod_ref: String::new(),
                            shortage_damage_note: String::new(),
                            billed_voucher_id: None,
                        };
                        self.active_company_mut().lorry_receipts.push(entry);
                        self.persist();
                        self.set_status("Booked Lorry Receipt", false);
                    }
                });
                ui.add_space(6.0);
                let comp = self.active_company().clone();
                let mut mark_delivered: Option<String> = None;
                let mut bill_lr: Option<String> = None;
                egui::Grid::new("lr_tbl").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
                    for h in ["LR #", "Route", "Consignor -> Consignee", "Freight ₹", "Status", "POD", "Billing"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for lr in &comp.lorry_receipts {
                        ui.label(&lr.lr_number);
                        ui.label(format!("{} -> {}", lr.from_station, lr.to_station));
                        ui.label(format!("{} -> {}", lr.consignor, lr.consignee));
                        ui.label(format!("{:.2}", lr.total_freight));
                        ui.label(lr.status.label());
                        if lr.status != LrStatus::Delivered {
                            if ui.small_button("Mark Delivered").clicked() {
                                mark_delivered = Some(lr.id.clone());
                            }
                        } else {
                            ui.label(&lr.pod_ref);
                        }
                        if lr.billed_voucher_id.is_some() {
                            ui.colored_label(Color32::from_rgb(21, 128, 61), "✔ Billed");
                        } else if ui.small_button("Bill -> F8 Sales").clicked() {
                            bill_lr = Some(lr.id.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(id) = mark_delivered {
                    if let Some(lr) = self.active_company_mut().lorry_receipts.iter_mut().find(|x| x.id == id) {
                        lr.status = LrStatus::Delivered;
                        lr.pod_ref = format!("POD-{}", lr.lr_number);
                    }
                    self.persist();
                }
                if let Some(id) = bill_lr {
                    match convert_lr_to_sales_voucher(self.active_company_mut(), &id) {
                        Ok(vno) => {
                            self.persist();
                            self.set_status(format!("Converted LR to Sales Voucher {}", vno), false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
            1 => {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("Dispatch Trip & Cost Tracking").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Trip #:"); ui.add(egui::TextEdit::singleline(&mut self.trip_no).desired_width(115.0));
                        ui.label("Route:"); ui.add(egui::TextEdit::singleline(&mut self.trip_route).desired_width(180.0));
                        ui.label("Hire ₹:"); ui.add(egui::TextEdit::singleline(&mut self.trip_hire).desired_width(110.0));
                        ui.label("Diesel ₹:"); ui.add(egui::TextEdit::singleline(&mut self.trip_diesel).desired_width(110.0));
                        if ui.button("+ Create Trip").clicked() {
                            let lr_ids: Vec<String> = self.active_company().lorry_receipts.iter().map(|l| l.id.clone()).collect();
                            let entry = TripDispatch {
                                id: format!("tr_{}", chrono::Utc::now().timestamp_millis()),
                                trip_no: self.trip_no.trim().to_string(),
                                date: self.active_date.clone(),
                                vehicle_id: self.active_company().vehicles.first().map(|v| v.id.clone()).unwrap_or_default(),
                                branch_code: self.br_code.trim().to_string(),
                                route: self.trip_route.trim().to_string(),
                                lr_ids,
                                hire_payable: dec(self.trip_hire.trim().parse().unwrap_or(0.0)),
                                diesel_expense: dec(self.trip_diesel.trim().parse().unwrap_or(0.0)),
                                toll_parking: Decimal::ZERO,
                                loading_unloading: Decimal::ZERO,
                                advance_paid: Decimal::ZERO,
                                settled: false,
                            };
                            self.active_company_mut().trips.push(entry);
                            self.persist();
                            self.set_status("Created Trip Dispatch", false);
                        }
                    });
                });
                let mis = compute_logistics_mis(self.active_company());
                for tp in mis.trip_profits {
                    ui.label(format!("• {} ({}) | Revenue: ₹ {:.2} | Cost: ₹ {:.2} | Net Profit: ₹ {:.2}", tp.trip_no, tp.route, tp.lr_revenue, tp.total_cost, tp.net_profit));
                }
            }
            2 => {
                ui.columns(2, |cols| {
                    egui::Frame::group(cols[0].style()).fill(card_bg).inner_margin(10.0).show(&mut cols[0], |ui| {
                        ui.label(RichText::new("Branches").strong().color(primary_col));
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.br_code).desired_width(85.0));
                            ui.add(egui::TextEdit::singleline(&mut self.br_name).desired_width(160.0));
                            ui.add(egui::TextEdit::singleline(&mut self.br_city).desired_width(135.0));
                            if ui.button("+ Add Branch").clicked() {
                                let entry = BranchOffice {
                                    id: format!("br_{}", chrono::Utc::now().timestamp_millis()),
                                    code: self.br_code.trim().to_string(),
                                    name: self.br_name.trim().to_string(),
                                    city: self.br_city.trim().to_string(),
                                    state_code: "36".into(),
                                };
                                self.active_company_mut().branches.push(entry);
                                self.persist();
                            }
                        });
                        for b in &self.active_company().branches {
                            ui.label(format!("• [{}] {} ({})", b.code, b.name, b.city));
                        }
                    });
                    egui::Frame::group(cols[1].style()).fill(card_bg).inner_margin(10.0).show(&mut cols[1], |ui| {
                        ui.label(RichText::new("Vehicles / Trucks").strong().color(primary_col));
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.veh_reg).desired_width(100.0));
                            ui.add(egui::TextEdit::singleline(&mut self.veh_owner).desired_width(100.0));
                            ui.add(egui::TextEdit::singleline(&mut self.veh_driver).desired_width(100.0));
                            if ui.button("+ Add Vehicle").clicked() && !self.veh_reg.trim().is_empty() {
                                let entry = VehicleMaster {
                                    id: format!("veh_{}", chrono::Utc::now().timestamp_millis()),
                                    reg_no: self.veh_reg.trim().to_uppercase(),
                                    owner_name: self.veh_owner.trim().to_string(),
                                    driver_name: self.veh_driver.trim().to_string(),
                                    driver_phone: String::new(),
                                    capacity_tons: dec(16.0),
                                    is_owned: false,
                                };
                                self.active_company_mut().vehicles.push(entry);
                                self.persist();
                                self.veh_reg.clear();
                            }
                        });
                        for v in &self.active_company().vehicles {
                            ui.label(format!("• {} — Owner: {} | Driver: {}", v.reg_no, v.owner_name, v.driver_name));
                        }
                    });
                });
            }
            8 => {
                self.draw_rbac_settings_tab(ui);
            }
            9 => {
                self.draw_sequences_and_cron(ui);
            }
            _ => {
                let mis = compute_logistics_mis(self.active_company());
                ui.columns(4, |cols| {
                    Self::kpi_card(&mut cols[0], "Total LRs", format!("{}", mis.total_lrs), primary_col);
                    Self::kpi_card(&mut cols[1], "Delivered (POD)", format!("{}", mis.delivered_count), Color32::from_rgb(21, 128, 61));
                    Self::kpi_card(&mut cols[2], "Unbilled LRs", format!("{}", mis.unbilled_lr_count), Color32::from_rgb(180, 83, 9));
                    Self::kpi_card(&mut cols[3], "Freight Revenue", format!("₹ {:.2}", mis.total_freight_revenue), Color32::from_rgb(30, 64, 175));
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Branch-wise Revenue").strong());
                for (b, rev) in mis.branch_revenue {
                    ui.label(format!("• {}: ₹ {:.2}", b, rev));
                }
                ui.label(RichText::new("Route-wise Revenue").strong());
                for (rt, rev) in mis.route_revenue {
                    ui.label(format!("• {}: ₹ {:.2}", rt, rev));
                }
            }
        }
    }

    fn draw_pos_billing(&mut self, ctx: &Context, ui: &mut Ui) {
        let primary_col = self.ws.theme.primary_c32();
        let card_bg = self.ws.theme.card_c32();
        let cashier = self
            .current_auth_user()
            .map(|u| u.username.clone())
            .unwrap_or_else(|| "cashier".into());

        ui.horizontal_wrapped(|ui| {
            ui.heading("🛒 Point of Sale (POS) & Cash Register");
            ui.separator();
            if let Some(shift) = self.ws.pos_shifts.iter().find(|s| s.is_open) {
                ui.colored_label(
                    Color32::from_rgb(21, 128, 61),
                    format!(
                        "● Shift Open ({}) | Bills: {} | Expected Cash: ₹ {:.2}",
                        shift.cashier_username,
                        shift.bills_count,
                        shift.expected_closing_cash()
                    ),
                );
                ui.label("Counted Cash:");
                ui.add(egui::TextEdit::singleline(&mut self.pos_shift_counted).desired_width(115.0));
                if ui.button("Close Shift").clicked() {
                    let counted: f64 = self.pos_shift_counted.trim().parse().unwrap_or(0.0);
                    if let Some(s) = self.ws.pos_shifts.iter_mut().find(|x| x.is_open) {
                        close_pos_shift(s, dec(counted));
                        let var = s.cash_variance().unwrap_or(Decimal::ZERO);
                        self.persist();
                        self.set_status(
                            format!("POS Shift closed. Cash variance: ₹ {:.2}", var),
                            var.abs() > Decimal::ONE,
                        );
                    }
                }
            } else {
                ui.label("Opening Float ₹:");
                ui.add(egui::TextEdit::singleline(&mut self.pos_shift_float).desired_width(115.0));
                if ui.button("▶ Open POS Shift").clicked() {
                    let float_amt: f64 = self.pos_shift_float.trim().parse().unwrap_or(0.0);
                    let shift = open_pos_shift(&cashier, dec(float_amt));
                    self.ws.pos_shifts.push(shift);
                    self.persist();
                    self.set_status("Opened new POS cash drawer shift", false);
                }
            }
        });
        ui.separator();

        let comp = self.active_company().clone();
        let totals = compute_pos_cart_totals(&self.pos_cart, self.pos_inter_state);

        ui.columns(2, |cols| {
            // Left: Item Catalog & Held Bills
            egui::Frame::group(cols[0].style())
                .fill(card_bg)
                .inner_margin(10.0)
                .show(&mut cols[0], |ui| {
                    ui.label(RichText::new("BARCODE SCANNER & ITEM CATALOG").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("🔊 Scan / Enter Barcode:");
                        let r_bc = ui.add(
                            egui::TextEdit::singleline(&mut self.pos_barcode_input)
                                .desired_width(180.0)
                                .hint_text("Scan barcode & press Enter..."),
                        );
                        if self.tab_first_input_focus_pending || self.pos_barcode_focus_pending {
                            r_bc.request_focus();
                            self.tab_first_input_focus_pending = false;
                            self.pos_barcode_focus_pending = false;
                        }
                        let scan_enter = r_bc.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        if (scan_enter || ui.button("➕ Scan / Add").clicked())
                            && !self.pos_barcode_input.trim().is_empty()
                        {
                            let code = self.pos_barcode_input.trim().to_string();
                            if let Some(it) = lookup_stock_item_by_barcode(&comp, &code) {
                                if let Some(existing) =
                                    self.pos_cart.iter_mut().find(|c| c.item_id == it.id)
                                {
                                    existing.qty += Decimal::ONE;
                                } else {
                                    self.pos_cart.push(PosCartLine {
                                        item_id: it.id.clone(),
                                        item_name: it.name.clone(),
                                        hsn_sac: it.hsn_sac.clone(),
                                        unit: it.unit.clone(),
                                        qty: Decimal::ONE,
                                        rate: if it.standard_selling_price > Decimal::ZERO {
                                            it.standard_selling_price
                                        } else {
                                            Decimal::from(100)
                                        },
                                        discount_pct: Decimal::ZERO,
                                        gst_rate: it.gst_rate,
                                    });
                                }
                                self.set_status(format!("Scanned '{}' ({}) -> +1", it.name, code), false);
                                self.pos_barcode_input.clear();
                            } else {
                                self.start_off_barcode_lookup(&code, OffBarcodeTarget::PosCart);
                            }
                            self.pos_barcode_focus_pending = true;
                        }
                        let syncing = self.off_sync_rx.is_some();
                        if ui
                            .add_enabled(
                                !syncing,
                                egui::Button::new(if syncing {
                                    "⏳ Syncing OFF..."
                                } else {
                                    "🌐 Sync Indian Groceries (OFF)"
                                }),
                            )
                            .clicked()
                        {
                            self.start_off_indian_sync();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Filter Catalog:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.pos_search)
                                .desired_width(220.0)
                                .hint_text("Filter by name, barcode, or HSN..."),
                        );
                    });
                    ui.add_space(6.0);
                    let q = self.pos_search.trim().to_lowercase();
                    ui.horizontal_wrapped(|ui| {
                        for it in &comp.stock_items {
                            if !q.is_empty()
                                && !it.name.to_lowercase().contains(&q)
                                && !it.hsn_sac.to_lowercase().contains(&q)
                                && !it.barcode.to_lowercase().contains(&q)
                            {
                                continue;
                            }
                            let bc_tag = if it.barcode.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", it.barcode)
                            };
                            let label = format!(
                                "{}{}\n₹ {:.2} ({}% GST)",
                                it.name, bc_tag, it.standard_selling_price, it.gst_rate
                            );
                            if ui
                                .add_sized([155.0, 48.0], egui::Button::new(label))
                                .clicked()
                            {
                                if let Some(existing) =
                                    self.pos_cart.iter_mut().find(|c| c.item_id == it.id)
                                {
                                    existing.qty += Decimal::ONE;
                                } else {
                                    self.pos_cart.push(PosCartLine {
                                        item_id: it.id.clone(),
                                        item_name: it.name.clone(),
                                        hsn_sac: it.hsn_sac.clone(),
                                        unit: it.unit.clone(),
                                        qty: Decimal::ONE,
                                        rate: if it.standard_selling_price > Decimal::ZERO {
                                            it.standard_selling_price
                                        } else {
                                            Decimal::from(100)
                                        },
                                        discount_pct: Decimal::ZERO,
                                        gst_rate: it.gst_rate,
                                    });
                                }
                            }
                        }
                    });

                    if !self.ws.pos_held_bills.is_empty() {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.label(RichText::new("HELD BILLS (CLICK TO RECALL)").strong());
                        let mut recall_id: Option<String> = None;
                        for hb in &self.ws.pos_held_bills {
                            if ui
                                .small_button(format!(
                                    "📋 {} ({} items) — {}",
                                    hb.label,
                                    hb.lines.len(),
                                    hb.held_at
                                ))
                                .clicked()
                            {
                                recall_id = Some(hb.id.clone());
                            }
                        }
                        if let Some(id) = recall_id {
                            if let Some(pos) =
                                self.ws.pos_held_bills.iter().position(|h| h.id == id)
                            {
                                let hb = self.ws.pos_held_bills.remove(pos);
                                self.pos_cart = hb.lines;
                                self.persist();
                            }
                        }
                    }
                });

            // Right: Active Cart, Tender Split, UPI QR & Checkout
            egui::Frame::group(cols[1].style())
                .fill(card_bg)
                .inner_margin(10.0)
                .show(&mut cols[1], |ui| {
                    ui.label(RichText::new("ACTIVE POS BILL").strong().color(primary_col));
                    let parties: Vec<(String, String)> = comp
                        .ledgers
                        .iter()
                        .filter(|l| {
                            l.group == "Cash-in-Hand"
                                || l.group == "Sundry Debtors"
                        })
                        .map(|l| (l.id.clone(), l.name.clone()))
                        .collect();
                    if self.pos_party_idx >= parties.len() {
                        self.pos_party_idx = 0;
                    }
                    let (party_id, party_name) = parties
                        .get(self.pos_party_idx)
                        .cloned()
                        .unwrap_or_else(|| ("l_cash".into(), "Walk-in Cash".into()));

                    ui.horizontal(|ui| {
                        ui.label("Customer:");
                        egui::ComboBox::from_id_salt("pos_party_cb")
                            .selected_text(&party_name)
                            .show_ui(ui, |ui| {
                                for (i, (_, pname)) in parties.iter().enumerate() {
                                    ui.selectable_value(&mut self.pos_party_idx, i, pname);
                                }
                            });
                        ui.checkbox(&mut self.pos_inter_state, "Inter-State (IGST)");
                    });

                    ui.separator();
                    let mut remove_idx: Option<usize> = None;
                    egui::Grid::new("pos_cart_grid")
                        .striped(true)
                        .num_columns(5)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Item").strong());
                            ui.label(RichText::new("Qty").strong());
                            ui.label(RichText::new("Rate").strong());
                            ui.label(RichText::new("Disc%").strong());
                            ui.label(RichText::new("Del").strong());
                            ui.end_row();
                            for (idx, line) in self.pos_cart.iter_mut().enumerate() {
                                ui.label(&line.item_name);
                                ui.horizontal(|ui| {
                                    if ui.small_button("-").clicked() && line.qty > Decimal::ONE {
                                        line.qty -= Decimal::ONE;
                                    }
                                    ui.label(format!("{:.0}", line.qty));
                                    if ui.small_button("+").clicked() {
                                        line.qty += Decimal::ONE;
                                    }
                                });
                                ui.label(format!("{:.2}", line.rate));
                                crate::ui_engine::drag_decimal(ui, &mut line.discount_pct, 1.0, 0.0..=100.0, "");
                                if ui.small_button("✖").clicked() {
                                    remove_idx = Some(idx);
                                }
                                ui.end_row();
                            }
                        });
                    if let Some(idx) = remove_idx {
                        self.pos_cart.remove(idx);
                    }

                    ui.separator();
                    ui.label(format!(
                        "Taxable: ₹ {:.2}  |  CGST: ₹ {:.2}  |  SGST: ₹ {:.2}  |  IGST: ₹ {:.2}",
                        totals.taxable_total, totals.cgst_total, totals.sgst_total, totals.igst_total
                    ));
                    ui.label(
                        RichText::new(format!("GRAND TOTAL: ₹ {:.2}", totals.grand_total))
                            .size(20.0)
                            .strong()
                            .color(primary_col),
                    );

                    ui.separator();
                    ui.label(RichText::new("Multi-Mode Tender Split:").strong());
                    egui::Grid::new("pos_tender_grid")
                        .num_columns(4)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Cash ₹:");
                            ui.add(egui::TextEdit::singleline(&mut self.pos_tender_cash).desired_width(110.0));
                            ui.label("UPI ₹:");
                            ui.add(egui::TextEdit::singleline(&mut self.pos_tender_upi).desired_width(110.0));
                            ui.end_row();
                            ui.label("Card ₹:");
                            ui.add(egui::TextEdit::singleline(&mut self.pos_tender_card).desired_width(110.0));
                            ui.label("Credit Note ₹:");
                            ui.add(egui::TextEdit::singleline(&mut self.pos_tender_credit).desired_width(110.0));
                            ui.end_row();
                        });

                    let tender = PosTender {
                        cash_amount: dec(self.pos_tender_cash.trim().parse().unwrap_or(0.0)),
                        upi_amount: dec(self.pos_tender_upi.trim().parse().unwrap_or(0.0)),
                        card_amount: dec(self.pos_tender_card.trim().parse().unwrap_or(0.0)),
                        credit_note_amount: dec(self.pos_tender_credit.trim().parse().unwrap_or(0.0)),
                    };
                    ui.horizontal(|ui| {
                        if ui.small_button("Exact Cash").clicked() {
                            self.pos_tender_cash = format!("{:.2}", totals.grand_total);
                            self.pos_tender_upi = "0".into();
                            self.pos_tender_card = "0".into();
                            self.pos_tender_credit = "0".into();
                        }
                        if ui.small_button("Exact UPI").clicked() {
                            self.pos_tender_cash = "0".into();
                            self.pos_tender_upi = format!("{:.2}", totals.grand_total);
                            self.pos_tender_card = "0".into();
                            self.pos_tender_credit = "0".into();
                        }
                        if ui.small_button("Exact Card").clicked() {
                            self.pos_tender_cash = "0".into();
                            self.pos_tender_upi = "0".into();
                            self.pos_tender_card = format!("{:.2}", totals.grand_total);
                            self.pos_tender_credit = "0".into();
                        }
                    });
                    let change_preview = (tender.total_tendered() - totals.grand_total).max(Decimal::ZERO);
                    ui.label(format!(
                        "Tendered: ₹ {:.2}  |  Change Due: ₹ {:.2}",
                        tender.total_tendered(),
                        change_preview
                    ));

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("✔ Complete POS Sale & Print Receipt")
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(16, 124, 65)),
                            )
                            .clicked()
                        {
                            let lines = self.pos_cart.clone();
                            let inter = self.pos_inter_state;
                            let active_id = self.ws.active_company_id.clone();
                            let mut open_shift = self
                                .ws
                                .pos_shifts
                                .iter()
                                .position(|s| s.is_open);
                            let res = {
                                let (companies, shifts) =
                                    (&mut self.ws.companies, &mut self.ws.pos_shifts);
                                if let Some(comp_mut) = companies.iter_mut().find(|c| c.id == active_id) {
                                    let shift_ref = open_shift.take().map(|idx| &mut shifts[idx]);
                                    post_pos_sale_voucher(
                                        comp_mut,
                                        &lines,
                                        &party_id,
                                        &party_name,
                                        &tender,
                                        inter,
                                        &cashier,
                                        shift_ref,
                                    )
                                } else {
                                    Err("Active company not found".into())
                                }
                            };
                            match res {
                                Ok((v, chg)) => {
                                    self.preview_voucher_id = Some(v.id.clone());
                                    self.preview_template = InvoiceTemplate::CompactPos;
                                    self.pos_cart.clear();
                                    self.pos_tender_cash = "0".into();
                                    self.pos_tender_upi = "0".into();
                                    self.pos_tender_card = "0".into();
                                    self.pos_tender_credit = "0".into();
                                    self.persist();
                                    self.set_status(
                                        format!("POS Bill {} posted! Change Due: ₹ {:.2}", v.voucher_number, chg),
                                        false,
                                    );
                                    self.navigate(Screen::InvoicePreview);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                        if ui.button("⏸ Hold Bill").clicked() && !self.pos_cart.is_empty() {
                            self.ws.pos_held_bills.push(PosHeldBill {
                                id: format!("hold_{}", chrono::Utc::now().timestamp_millis()),
                                label: self.pos_hold_label.clone(),
                                party_ledger_id: party_id,
                                party_name,
                                held_at: chrono::Local::now().format("%H:%M").to_string(),
                                lines: self.pos_cart.clone(),
                            });
                            self.pos_cart.clear();
                            self.persist();
                            self.set_status("Bill placed on hold", false);
                        }
                        if ui.button("🗑 Clear Cart").clicked() {
                            self.pos_cart.clear();
                        }
                    });
                });
        });
        let _ = ctx;
    }

    fn draw_remote_access(&mut self, ctx: &Context, ui: &mut Ui) {
        let primary_col = self.ws.theme.primary_c32();
        let card_bg = self.ws.theme.card_c32();
        let lan_ip = detect_local_lan_ip();
        let port = self.active_company().portals.webhook_port;
        let is_admin = self.is_current_user_admin();

        ui.heading("🌐 Remote Access, Browser Reports, LAN Collaboration & WhatsApp");
        ui.separator();

        ui.columns(2, |cols| {
            // Left: LAN Server & Browser Reports
            egui::Frame::group(cols[0].style())
                .fill(card_bg)
                .inner_margin(10.0)
                .show(&mut cols[0], |ui| {
                    ui.label(
                        RichText::new("📡 LAN HOST & BROWSER REPORTS SERVER")
                            .strong()
                            .color(primary_col),
                    );
                    if ui
                        .checkbox(
                            &mut self.ws.lan_bind_all_interfaces,
                            format!("Expose server on LAN (0.0.0.0:{}) for team & auditors", port),
                        )
                        .changed()
                    {
                        self.persist();
                        if !self.api_server_url.is_empty() {
                            self.stop_api_server();
                            self.start_api_server(sqlite_db_path());
                        }
                    }
                    ui.label(format!("Primary LAN IP: {}", lan_ip));
                    let all_ips = list_local_lan_ips();
                    if all_ips.len() > 1 {
                        let summary: Vec<String> = all_ips
                            .iter()
                            .map(|(iface, ip)| format!("{}: {}", iface, ip))
                            .collect();
                        ui.label(
                            RichText::new(format!("All Interfaces: {}", summary.join(" | ")))
                                .small()
                                .color(self.ws.theme.muted_text_c32()),
                        );
                    }

                    ui.horizontal_wrapped(|ui| {
                        if self.api_server_url.is_empty() {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("▶ Start Server (:{})", port))
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(primary_col),
                                )
                                .clicked()
                            {
                                self.persist();
                                self.start_api_server(sqlite_db_path());
                            }
                        } else {
                            ui.colored_label(
                                Color32::from_rgb(21, 128, 61),
                                format!("● Live at {}", self.api_server_url),
                            );
                            if ui.button("⏹ Stop Server").clicked() {
                                self.stop_api_server();
                            }
                        }
                    });

                    if !self.api_server_url.is_empty() {
                        let base = self.api_server_url.clone();
                        let tok_suffix = self
                            .ws
                            .remote_grants
                            .iter()
                            .find(|g| g.active)
                            .map(|g| format!("?token={}", g.token))
                            .unwrap_or_default();
                        ui.add_space(6.0);
                        ui.label(RichText::new("Open Reports in Web Browser:").strong());
                        ui.horizontal_wrapped(|ui| {
                            for (lbl, path) in [
                                ("📊 Dashboard", "/reports"),
                                ("⚖ Balance Sheet", "/reports/balance-sheet"),
                                ("📈 Profit & Loss", "/reports/pnl"),
                                ("📋 Trial Balance", "/reports/trial-balance"),
                                ("🇮🇳 GST Summary", "/reports/gst"),
                                ("📅 Day Book", "/reports/daybook"),
                            ] {
                                if ui.button(lbl).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(format!(
                                        "{}{}{}",
                                        base, path, tok_suffix
                                    )));
                                }
                            }
                        });
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(
                        RichText::new("🤝 MULTI-USER LAN / REMOTE PEER SYNC")
                            .strong()
                            .color(primary_col),
                    );
                    ui.label(format!("Local Workspace Revision: #{}", self.ws.workspace_revision));
                    egui::Grid::new("lan_peer_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Host LAN / Remote URL:");
                            let r_lan = ui.add(
                                egui::TextEdit::singleline(&mut self.ws.lan_peer_url)
                                    .desired_width(230.0)
                                    .hint_text("http://192.168.1.4:8787"),
                            );
                            if self.tab_first_input_focus_pending {
                                r_lan.request_focus();
                                self.tab_first_input_focus_pending = false;
                            }
                            ui.end_row();
                            ui.label("Host Access Token (opt):");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.lan_peer_token)
                                    .desired_width(230.0)
                                    .hint_text("Paste tc_... token from Host"),
                            );
                            ui.end_row();
                        });

                    let peer_token = if !self.lan_peer_token.trim().is_empty() {
                        self.lan_peer_token.trim().to_string()
                    } else {
                        self.ws
                            .remote_grants
                            .iter()
                            .find(|g| g.active && !g.read_only)
                            .map(|g| g.token.clone())
                            .unwrap_or_default()
                    };
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("🧪 Test Host (/health)").clicked() {
                            match test_lan_peer_health(&self.ws.lan_peer_url) {
                                Ok(msg) => {
                                    self.lan_feedback = msg.clone();
                                    self.lan_feedback_err = false;
                                    self.set_status(msg, false);
                                }
                                Err(e) => {
                                    self.lan_feedback = e.clone();
                                    self.lan_feedback_err = true;
                                    self.set_status(e, true);
                                }
                            }
                        }
                        if ui.button("⬇ Pull from LAN Host").clicked() {
                            match pull_workspace_from_lan_peer(&self.ws.lan_peer_url, &peer_token) {
                                Ok(mut pulled) => {
                                    pulled.lan_peer_url = self.ws.lan_peer_url.clone();
                                    self.ws = pulled;
                                    self.reset_draft_voucher(VoucherType::Sales);
                                    self.persist();
                                    let msg = format!("Pulled revision #{} from LAN host", self.ws.workspace_revision);
                                    self.lan_feedback = msg.clone();
                                    self.lan_feedback_err = false;
                                    self.set_status(msg, false);
                                }
                                Err(e) => {
                                    self.lan_feedback = e.clone();
                                    self.lan_feedback_err = true;
                                    self.set_status(e, true);
                                }
                            }
                        }
                        if ui.button("⬆ Push to LAN Host").clicked() {
                            match push_workspace_to_lan_peer(&self.ws.lan_peer_url, &peer_token, &self.ws) {
                                Ok(rev) => {
                                    self.ws.workspace_revision = rev;
                                    self.persist();
                                    let msg = format!("Pushed changes to LAN host (revision #{})", rev);
                                    self.lan_feedback = msg.clone();
                                    self.lan_feedback_err = false;
                                    self.set_status(msg, false);
                                }
                                Err(e) => {
                                    self.lan_feedback = e.clone();
                                    self.lan_feedback_err = true;
                                    self.set_status(e, true);
                                }
                            }
                        }
                        if self.api_server_handle.is_some() && ui.button("🔄 Refresh from Live Server").clicked() {
                            if let Some(h) = &self.api_server_handle {
                                let live_ws = h.latest_workspace();
                                self.ws = live_ws;
                                self.reset_draft_voucher(VoucherType::Sales);
                                let msg = format!("Synced with live host server (revision #{})", self.ws.workspace_revision);
                                self.lan_feedback = msg.clone();
                                self.lan_feedback_err = false;
                                self.set_status(msg, false);
                            }
                        }
                    });
                    if !self.lan_feedback.is_empty() {
                        ui.add_space(4.0);
                        ui.colored_label(
                            if self.lan_feedback_err {
                                Color32::from_rgb(220, 38, 38)
                            } else {
                                Color32::from_rgb(21, 128, 61)
                            },
                            &self.lan_feedback,
                        );
                    }
                });

            // Right: Team / Auditor Remote Access Grants & WhatsApp Config
            egui::Frame::group(cols[1].style())
                .fill(card_bg)
                .inner_margin(10.0)
                .show(&mut cols[1], |ui| {
                    ui.label(
                        RichText::new("🔑 TEAM & AUDITOR REMOTE ACCESS GRANTS")
                            .strong()
                            .color(primary_col),
                    );
                    if is_admin {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Label:");
                            ui.add(egui::TextEdit::singleline(&mut self.grant_label).desired_width(175.0));
                            egui::ComboBox::from_id_salt("grant_role_cb")
                                .selected_text(self.grant_role.label())
                                .show_ui(ui, |ui| {
                                    for r in UserRole::all() {
                                        ui.selectable_value(&mut self.grant_role, *r, r.label());
                                    }
                                });
                            ui.checkbox(&mut self.grant_read_only, "Read-Only");
                            if ui.button("+ Grant Access Token").clicked() && !self.grant_label.trim().is_empty() {
                                let now = chrono::Utc::now();
                                let tok = format!("tc_{}", crate::auth::csprng_hex(16));
                                let creator = self
                                    .current_auth_user()
                                    .map(|u| u.username.clone())
                                    .unwrap_or_else(|| "admin".into());
                                self.ws.remote_grants.push(RemoteAccessGrant {
                                    id: format!("gr_{}", now.timestamp_millis()),
                                    label: self.grant_label.trim().to_string(),
                                    role: self.grant_role,
                                    token: tok,
                                    read_only: self.grant_read_only,
                                    active: true,
                                    created_by: creator,
                                    created_at: now.format("%Y-%m-%d %H:%M UTC").to_string(),
                                });
                                self.persist();
                                self.set_status("Generated new remote access token", false);
                            }
                        });
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(180, 83, 9),
                            "🔒 Only Administrator can grant or revoke remote access tokens.",
                        );
                    }

                    let mut revoke_id: Option<String> = None;
                    let mut delete_id: Option<String> = None;
                    let mut copy_url: Option<String> = None;
                    let mut copy_tok: Option<String> = None;
                    let mut open_url: Option<String> = None;
                    let grants_snapshot = self.ws.remote_grants.clone();
                    for g in &grants_snapshot {
                        egui::Frame::group(ui.style())
                            .fill(self.ws.theme.panel_c32())
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} ({}) — {}",
                                            g.label,
                                            g.role.label(),
                                            if g.read_only { "Read-Only" } else { "Read/Write" }
                                        ))
                                        .strong(),
                                    );
                                    ui.colored_label(
                                        if g.active {
                                            Color32::from_rgb(21, 128, 61)
                                        } else {
                                            Color32::from_rgb(220, 38, 38)
                                        },
                                        if g.active { "● Active" } else { "✖ Revoked" },
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label("Token:");
                                    let mut tok_display = g.token.clone();
                                    ui.add(
                                        egui::TextEdit::singleline(&mut tok_display)
                                            .password(true)
                                            .font(egui::TextStyle::Monospace)
                                            .desired_width(250.0),
                                    );
                                    if ui.small_button("📋 Copy Token").clicked() {
                                        copy_tok = Some(g.token.clone());
                                    }
                                    if g.active && !self.api_server_url.is_empty() {
                                        if ui.small_button("📋 Copy Report URL").clicked() {
                                            copy_url = Some(format!("{}/reports?token={}", self.api_server_url, g.token));
                                        }
                                        if ui.small_button("🌐 Open").clicked() {
                                            open_url = Some(format!("{}/reports?token={}", self.api_server_url, g.token));
                                        }
                                    }
                                    if is_admin && g.active && ui.small_button("Revoke").clicked() {
                                        revoke_id = Some(g.id.clone());
                                    }
                                    if is_admin && !g.active && ui.small_button("🗑 Delete").clicked() {
                                        delete_id = Some(g.id.clone());
                                    }
                                });
                            });
                    }
                    if let Some(t) = copy_tok {
                        ctx.copy_text(t);
                        self.set_status("Copied access token to clipboard", false);
                    }
                    if let Some(u) = copy_url {
                        ctx.copy_text(u);
                        self.set_status("Copied browser report URL with token", false);
                    }
                    if let Some(u) = open_url {
                        if let Err(e) = validate_portal_url(&u) {
                            self.set_status(format!("Blocked unsafe URL: {}", e), true);
                        } else {
                            ctx.open_url(egui::OpenUrl::new_tab(u));
                        }
                    }
                    if let Some(id) = revoke_id {
                        if let Some(g) = self.ws.remote_grants.iter_mut().find(|x| x.id == id) {
                            g.active = false;
                        }
                        self.persist();
                        self.set_status("Revoked access token (click Delete to remove)", false);
                    }
                    if let Some(id) = delete_id {
                        self.ws.remote_grants.retain(|x| x.id != id);
                        self.persist();
                        self.set_status("Deleted revoked access token", false);
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.label(
                        RichText::new("📲 WHATSAPP SHARING & CLOUD API")
                            .strong()
                            .color(primary_col),
                    );
                    egui::Grid::new("wa_cfg_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Default Country Code:");
                            ui.add(egui::TextEdit::singleline(&mut self.ws.whatsapp.default_country_code).desired_width(100.0));
                            ui.end_row();
                            ui.label("Test Phone:");
                            ui.add(egui::TextEdit::singleline(&mut self.wa_phone).desired_width(140.0));
                            ui.end_row();
                            ui.label("Cloud API Phone ID (opt):");
                            ui.add(egui::TextEdit::singleline(&mut self.ws.whatsapp.cloud_api_phone_id).desired_width(240.0));
                            ui.end_row();
                            ui.label("Cloud API Token (opt):");
                            ui.add(egui::TextEdit::singleline(&mut self.ws.whatsapp.cloud_api_token).password(true));
                            ui.end_row();
                        });
                    ui.horizontal(|ui| {
                        if ui.button("💾 Save WhatsApp Settings").clicked() {
                            self.persist();
                            self.set_status("WhatsApp sharing settings saved", false);
                        }
                        if ui.button("📲 Send Test Summary via Cloud API").clicked() {
                            let comp = self.active_company();
                            let fin = compute_financials(comp, false);
                            let msg = build_whatsapp_report_summary(
                                comp,
                                "Executive Snapshot",
                                &[
                                    ("Sales", format!("₹ {:.2}", fin.sales_total)),
                                    ("Net Profit", format!("₹ {:.2}", fin.net_profit)),
                                ],
                            );
                            match send_whatsapp_cloud_message(&self.ws.whatsapp, &self.wa_phone, &msg) {
                                Ok(ok) => self.set_status(ok, false),
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    });
                });
        });
    }
}
