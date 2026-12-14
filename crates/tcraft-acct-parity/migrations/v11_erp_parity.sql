-- Migration v11: ERP Accounting, Inventory, GST, Banking & Payroll Parity Tables
CREATE TABLE IF NOT EXISTS erp_voucher_classes (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    voucher_type TEXT NOT NULL,
    name TEXT NOT NULL,
    default_party_group TEXT,
    auto_ledgers_json TEXT NOT NULL,
    UNIQUE(company_id, voucher_type, name)
);

CREATE TABLE IF NOT EXISTS erp_scenarios (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    name TEXT NOT NULL,
    include_actuals INTEGER NOT NULL DEFAULT 1,
    include_voucher_types_json TEXT NOT NULL,
    exclude_voucher_types_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS erp_party_credit_msme (
    ledger_id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    credit_limit TEXT NOT NULL DEFAULT '0',
    credit_days INTEGER NOT NULL DEFAULT 0,
    enforce_hard_block INTEGER NOT NULL DEFAULT 0,
    msme_type TEXT NOT NULL DEFAULT 'None',
    udyam_number TEXT,
    msme_written_agreement INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS erp_price_lists (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    price_level TEXT NOT NULL,
    stock_item_id TEXT NOT NULL,
    effective_from TEXT NOT NULL,
    from_qty TEXT NOT NULL DEFAULT '0',
    to_qty TEXT,
    rate TEXT NOT NULL,
    discount_pct TEXT NOT NULL DEFAULT '0'
);

CREATE TABLE IF NOT EXISTS erp_job_work_orders (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    direction TEXT NOT NULL,
    order_no TEXT NOT NULL,
    order_date TEXT NOT NULL,
    due_date TEXT NOT NULL,
    party_ledger_id TEXT NOT NULL,
    finished_item_id TEXT NOT NULL,
    bom_id TEXT,
    target_qty TEXT NOT NULL,
    received_qty TEXT NOT NULL DEFAULT '0',
    process_nature TEXT,
    status TEXT NOT NULL DEFAULT 'Open'
);

CREATE TABLE IF NOT EXISTS erp_company_gstins (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    gstin TEXT NOT NULL,
    state_code TEXT NOT NULL,
    registration_type TEXT NOT NULL,
    is_primary INTEGER NOT NULL DEFAULT 0,
    UNIQUE(company_id, gstin)
);

CREATE TABLE IF NOT EXISTS erp_gst_ims_reconciliation (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    gstin_id TEXT NOT NULL,
    return_period TEXT NOT NULL,
    invoice_type TEXT NOT NULL,
    supplier_gstin TEXT NOT NULL,
    invoice_no TEXT NOT NULL,
    invoice_date TEXT NOT NULL,
    portal_taxable TEXT NOT NULL,
    portal_igst TEXT NOT NULL,
    portal_cgst TEXT NOT NULL,
    portal_sgst TEXT NOT NULL,
    books_voucher_id TEXT,
    ims_action TEXT NOT NULL DEFAULT 'Pending',
    declared_itc_reduction TEXT NOT NULL DEFAULT '0',
    remarks TEXT
);

CREATE TABLE IF NOT EXISTS erp_bank_payment_limits (
    bank_ledger_id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    single_tx_limit TEXT NOT NULL,
    daily_tx_limit TEXT NOT NULL,
    bank_format TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS erp_pay_heads (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    name TEXT NOT NULL,
    head_type TEXT NOT NULL,
    calc_type TEXT NOT NULL,
    formula_expr TEXT,
    statutory_bucket TEXT
);
