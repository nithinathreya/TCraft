use crate::gst::generate_mock_irn;
use crate::models::*;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

pub fn default_tally_groups() -> Vec<AccountGroup> {
    vec![
        AccountGroup { name: "Capital Account".into(), parent: "Primary".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Reserves & Surplus".into(), parent: "Capital Account".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Loans (Liability)".into(), parent: "Primary".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Bank OD A/c".into(), parent: "Loans (Liability)".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Secured Loans".into(), parent: "Loans (Liability)".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Unsecured Loans".into(), parent: "Loans (Liability)".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Current Liabilities".into(), parent: "Primary".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Duties & Taxes".into(), parent: "Current Liabilities".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Provisions".into(), parent: "Current Liabilities".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Sundry Creditors".into(), parent: "Current Liabilities".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Fixed Assets".into(), parent: "Primary".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Investments".into(), parent: "Primary".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Current Assets".into(), parent: "Primary".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Stock-in-Hand".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Deposits (Asset)".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Loans & Advances (Asset)".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Sundry Debtors".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Cash-in-Hand".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Bank Accounts".into(), parent: "Current Assets".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Sales Accounts".into(), parent: "Primary".into(), nature: GroupNature::Income, is_gross_profit: true },
        AccountGroup { name: "Purchase Accounts".into(), parent: "Primary".into(), nature: GroupNature::Expenses, is_gross_profit: true },
        AccountGroup { name: "Direct Incomes".into(), parent: "Primary".into(), nature: GroupNature::Income, is_gross_profit: true },
        AccountGroup { name: "Direct Expenses".into(), parent: "Primary".into(), nature: GroupNature::Expenses, is_gross_profit: true },
        AccountGroup { name: "Indirect Incomes".into(), parent: "Primary".into(), nature: GroupNature::Income, is_gross_profit: false },
        AccountGroup { name: "Indirect Expenses".into(), parent: "Primary".into(), nature: GroupNature::Expenses, is_gross_profit: false },
        AccountGroup { name: "Branch / Divisions".into(), parent: "Primary".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Misc. Expenses (ASSET)".into(), parent: "Primary".into(), nature: GroupNature::Assets, is_gross_profit: false },
        AccountGroup { name: "Suspense A/c".into(), parent: "Primary".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Bank OCC A/c".into(), parent: "Loans (Liability)".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
        AccountGroup { name: "Retained Earnings".into(), parent: "Capital Account".into(), nature: GroupNature::Liabilities, is_gross_profit: false },
    ]
}

pub fn create_blank_company(id: &str, name: &str, state: &str, state_code: &str, gstin: &str) -> Company {
    Company {
        id: id.to_string(),
        name: name.to_string(),
        mailing_name: name.to_string(),
        addresses: vec!["101, Business Park, MG Road".to_string()],
        country: "India".to_string(),
        state: state.to_string(),
        state_code: state_code.to_string(),
        pin_code: "400001".to_string(),
        phone: "022-40001122".to_string(),
        mobile: "+91 98200 11223".to_string(),
        fax: "".to_string(),
        email: "accounts@example.in".to_string(),
        website: "".to_string(),
        currency_symbol: "₹".to_string(),
        currency_formal_name: "INR".to_string(),
        sub_unit: "Paise".to_string(),
        financial_year_start: "2026-04-01".to_string(),
        books_beginning_from: "2026-04-01".to_string(),
        features: CompanyFeatures {
            maintain_accounts: true,
            bill_wise_entry: true,
            cost_centres: true,
            interest_calculation: false,
            maintain_inventory: true,
            integrate_accounts_inventory: true,
            multiple_godowns: true,
            batches_expiry: false,
            enable_gst: true,
            gstin: gstin.to_string(),
            gst_registration_type: GstRegistrationType::Regular,
            enable_e_invoice: true,
            enable_e_way_bill: true,
            enable_tds: true,
            enable_payroll: true,
        },
        security: CompanySecurity {
            edit_log_enabled: true,
            vault_enabled: false,
            vault_password_hint: String::new(),
            user_access_control: false,
            admin_username: "admin".to_string(),
            tcraft_audit: true,
            vault_password_hash: String::new(),
            admin_password_hash: String::new(),
        },
        bank_accounts: Vec::new(),
        default_invoice_template: InvoiceTemplate::ClassicTaxInvoice,
        groups: default_tally_groups(),
        ledgers: vec![
            Ledger {
                id: "l_cash".into(),
                name: "Cash".into(),
                group: "Cash-in-Hand".into(),
                opening_balance: 50_000.0,
                opening_drcr: DrCr::Dr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_blank_capital".into(),
                name: "Capital Account".into(),
                group: "Capital Account".into(),
                opening_balance: 50_000.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_sales".into(),
                name: "GST Sales".into(),
                group: "Sales Accounts".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 18.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_purchase".into(),
                name: "GST Purchases".into(),
                group: "Purchase Accounts".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Dr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 18.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_cgst".into(),
                name: "CGST".into(),
                group: "Duties & Taxes".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_sgst".into(),
                name: "SGST".into(),
                group: "Duties & Taxes".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_igst".into(),
                name: "IGST".into(),
                group: "Duties & Taxes".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_salary".into(),
                name: "Salaries & Wages".into(),
                group: "Indirect Expenses".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Dr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_pf_pay".into(),
                name: "EPF Payable".into(),
                group: "Current Liabilities".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_pt_pay".into(),
                name: "Professional Tax Payable".into(),
                group: "Duties & Taxes".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
            Ledger {
                id: "l_tds_pay".into(),
                name: "TDS Payable (Sec 192)".into(),
                group: "Duties & Taxes".into(),
                opening_balance: 0.0,
                opening_drcr: DrCr::Cr,
                gstin: String::new(),
                state: state.into(),
                state_code: state_code.into(),
                pan: String::new(),
                address: String::new(),
                phone: String::new(),
                email: String::new(),
                credit_limit: 0.0,
                gst_rate: 0.0,
                is_bank_ledger: false,
                maintain_bill_by_bill: false,
                default_credit_days: 0,
            },
        ],
        cost_centres: vec![
            CostCentre { id: "cc_1".into(), name: "Head Office".into(), category: "Primary Cost Category".into() },
            CostCentre { id: "cc_2".into(), name: "Sales & Marketing".into(), category: "Primary Cost Category".into() },
        ],
        currencies: vec![
            CurrencyMaster { symbol: "₹".into(), formal_name: "INR".into(), rate_per_base: 1.0 },
            CurrencyMaster { symbol: "$".into(), formal_name: "USD".into(), rate_per_base: 84.5 },
        ],
        stock_groups: vec!["Electronics".into(), "Office Supplies".into(), "Services".into()],
        stock_categories: vec!["Enterprise".into(), "Standard".into()],
        units: vec![
            UnitOfMeasure { symbol: "NOS".into(), formal_name: "Numbers".into(), uqc: "NOS-NUMBERS".into(), decimal_places: 0 },
            UnitOfMeasure { symbol: "PCS".into(), formal_name: "Pieces".into(), uqc: "PCS-PIECES".into(), decimal_places: 0 },
            UnitOfMeasure { symbol: "KGS".into(), formal_name: "Kilograms".into(), uqc: "KGS-KILOGRAMS".into(), decimal_places: 2 },
        ],
        godowns: vec!["Main Location".into(), "Mumbai Warehouse".into()],
        stock_items: Vec::new(),
        employees: Vec::new(),
        employee_groups: vec!["Operations".into(), "Sales".into()],
        payroll_units: vec!["Days".into(), "Hrs".into()],
        gst_registrations: vec![GstRegistration {
            id: "gst_reg_1".into(),
            state: state.into(),
            state_code: state_code.into(),
            gstin: gstin.into(),
            registration_type: GstRegistrationType::Regular,
            is_default: true,
        }],
        vouchers: Vec::new(),
        edit_logs: Vec::new(),
        portals: crate::models::PortalSettings::default(),
        budgets: Vec::new(),
        tds_tcs_entries: Vec::new(),
        stock_batches: Vec::new(),
        reorder_levels: std::collections::HashMap::new(),
        attendance: Vec::new(),
        users: Vec::new(),
        branches: Vec::new(),
        vehicles: Vec::new(),
        lorry_receipts: Vec::new(),
        trips: Vec::new(),
    }
}

pub fn create_default_workspace() -> WorkspaceData {
    let mut c1 = create_blank_company(
        "comp_1",
        "Shree Ganesh Enterprises Pvt. Ltd.",
        "Maharashtra",
        "27",
        "27AABCS1429B1Z5",
    );
    c1.addresses = vec!["402, Trade Centre, Bandra Kurla Complex, Mumbai".into()];
    c1.email = "billing@shreeganesh.in".into();
    c1.bank_accounts.push(BankAccount {
        id: "bank_1".into(),
        bank_name: "HDFC Bank".into(),
        account_holder: "Shree Ganesh Enterprises Pvt. Ltd.".into(),
        account_number: "50200019283746".into(),
        ifsc_code: "HDFC0000240".into(),
        branch: "BKC Mumbai".into(),
        account_type: BankAccountType::Current,
        upi_id: "shreeganesh@hdfcbank".into(),
        upi_merchant_name: "Shree Ganesh Enterprises".into(),
        is_default: true,
        cheque_printing_enabled: true,
        opening_balance: 450_000.0,
        portal_url: "https://netbanking.hdfcbank.com".into(),
        cheque_books: Vec::new(),
    });

    c1.ledgers.retain(|l| l.id != "l_blank_capital");
    c1.ledgers.extend(vec![
        Ledger {
            id: "l_hdfc".into(),
            name: "HDFC Bank - Current A/c".into(),
            group: "Bank Accounts".into(),
            opening_balance: 450_000.0,
            opening_drcr: DrCr::Dr,
            gstin: String::new(),
            state: "Maharashtra".into(),
            state_code: "27".into(),
            pan: String::new(),
            address: "BKC, Mumbai".into(),
            phone: String::new(),
            email: String::new(),
            credit_limit: 0.0,
            gst_rate: 0.0,
            is_bank_ledger: true,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
        Ledger {
            id: "l_capital".into(),
            name: "Share Capital".into(),
            group: "Capital Account".into(),
            opening_balance: 500_000.0,
            opening_drcr: DrCr::Cr,
            gstin: String::new(),
            state: "Maharashtra".into(),
            state_code: "27".into(),
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: 0.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
        Ledger {
            id: "l_cust_mh".into(),
            name: "Bharat Tech Solutions (MH)".into(),
            group: "Sundry Debtors".into(),
            opening_balance: 0.0,
            opening_drcr: DrCr::Dr,
            gstin: "27AAACB2894G1ZN".into(),
            state: "Maharashtra".into(),
            state_code: "27".into(),
            pan: "AAACB2894G".into(),
            address: "Andheri East, Mumbai 400069".into(),
            phone: "+91 98201 55443".into(),
            email: "ap@bharattech.in".into(),
            credit_limit: 500_000.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
        Ledger {
            id: "l_cust_ka".into(),
            name: "Kaveri Retail Hub (KA)".into(),
            group: "Sundry Debtors".into(),
            opening_balance: 0.0,
            opening_drcr: DrCr::Dr,
            gstin: "29AABCK5123D1Z2".into(),
            state: "Karnataka".into(),
            state_code: "29".into(),
            pan: "AABCK5123D".into(),
            address: "Indiranagar, Bengaluru 560038".into(),
            phone: "+91 99001 77889".into(),
            email: "finance@kaveriretail.in".into(),
            credit_limit: 300_000.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
        Ledger {
            id: "l_supp_mh".into(),
            name: "Apex Hardware Distributors".into(),
            group: "Sundry Creditors".into(),
            opening_balance: 0.0,
            opening_drcr: DrCr::Cr,
            gstin: "27AAACA8821L1Z9".into(),
            state: "Maharashtra".into(),
            state_code: "27".into(),
            pan: "AAACA8821L".into(),
            address: "Lamington Road, Mumbai 400007".into(),
            phone: "+91 98190 33221".into(),
            email: "sales@apexdist.in".into(),
            credit_limit: 0.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
        Ledger {
            id: "l_rent".into(),
            name: "Office Rent".into(),
            group: "Indirect Expenses".into(),
            opening_balance: 0.0,
            opening_drcr: DrCr::Dr,
            gstin: String::new(),
            state: "Maharashtra".into(),
            state_code: "27".into(),
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: 0.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        },
    ]);

    c1.stock_items = vec![
        StockItem {
            id: "item_1".into(),
            name: "ThinkPad Enterprise Laptop".into(),
            group: "Electronics".into(),
            category: "Enterprise".into(),
            unit: "NOS".into(),
            godown: "Main Location".into(),
            hsn_sac: "84713010".into(),
            taxability: Taxability::Taxable,
            gst_rate: 18.0,
            cess_rate: 0.0,
            opening_qty: 12.0,
            opening_rate: 52_000.0,
            standard_selling_price: 68_000.0,
            is_service: false,
        },
        StockItem {
            id: "item_2".into(),
            name: "LaserJet Pro Network Printer".into(),
            group: "Electronics".into(),
            category: "Standard".into(),
            unit: "NOS".into(),
            godown: "Mumbai Warehouse".into(),
            hsn_sac: "84433210".into(),
            taxability: Taxability::Taxable,
            gst_rate: 18.0,
            cess_rate: 0.0,
            opening_qty: 8.0,
            opening_rate: 18_500.0,
            standard_selling_price: 24_500.0,
            is_service: false,
        },
        StockItem {
            id: "item_3".into(),
            name: "Annual IT Support Retainer".into(),
            group: "Services".into(),
            category: "Enterprise".into(),
            unit: "NOS".into(),
            godown: "Main Location".into(),
            hsn_sac: "998314".into(),
            taxability: Taxability::Taxable,
            gst_rate: 18.0,
            cess_rate: 0.0,
            opening_qty: 0.0,
            opening_rate: 0.0,
            standard_selling_price: 15_000.0,
            is_service: true,
        },
    ];

    c1.employees = vec![
        Employee {
            id: "emp_1".into(),
            name: "Rajesh Sharma".into(),
            group: "Operations".into(),
            designation: "Senior Accountant".into(),
            pan: "ABCPK1234L".into(),
            uan: "100987654321".into(),
            esi_number: String::new(),
            bank_account: "HDFC-00112233".into(),
            ifsc_code: "HDFC0000240".into(),
            monthly_basic: 45_000.0,
            hra: 18_000.0,
            conveyance: 3_000.0,
            pf_applicable: true,
            esi_applicable: false,
            pt_applicable: true,
            tds_monthly: 1_500.0,
        },
    ];

    let (irn1, ack1) = generate_mock_irn("27AABCS1429B1Z5", "INV/26-27/001", "2026-11-10");
    let v1 = Voucher {
        id: "v_1".into(),
        voucher_type: VoucherType::Sales,
        voucher_number: "INV/26-27/001".into(),
        date: "2026-11-10".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_cust_mh".into(),
        sales_or_purchase_ledger_id: "l_sales".into(),
        place_of_supply: "Maharashtra".into(),
        place_of_supply_code: "27".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_cust_mh".into(), drcr: DrCr::Dr, amount: 160_480.0, cost_centre: "Sales & Marketing".into() },
            VoucherLedgerEntry { ledger_id: "l_sales".into(), drcr: DrCr::Cr, amount: 136_000.0, cost_centre: "Sales & Marketing".into() },
            VoucherLedgerEntry { ledger_id: "l_cgst".into(), drcr: DrCr::Cr, amount: 12_240.0, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_sgst".into(), drcr: DrCr::Cr, amount: 12_240.0, cost_centre: String::new() },
        ],
        items: vec![
            VoucherItemLine {
                stock_item_id: "item_1".into(),
                description: "ThinkPad Enterprise Laptop".into(),
                hsn_sac: "84713010".into(),
                godown: "Main Location".into(),
                qty: 2.0,
                unit: "NOS".into(),
                rate: 68_000.0,
                discount_pct: 0.0,
                taxable_value: 136_000.0,
                gst_rate: 18.0,
                cgst: 12_240.0,
                sgst: 12_240.0,
                igst: 0.0,
                cess: 0.0,
                total: 160_480.0,
            },
        ],
        total_taxable: 136_000.0,
        total_cgst: 12_240.0,
        total_sgst: 12_240.0,
        total_igst: 0.0,
        total_cess: 0.0,
        grand_total: 160_480.0,
        narration: "Being 2 ThinkPad Laptops sold to Bharat Tech Solutions".into(),
        irn: irn1,
        ack_no: ack1,
        ack_date: "2026-11-10".into(),
        eway_bill_no: "341008912345".into(),
        bank_account_id: "bank_1".into(),
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: 0.0,
    };

    let (irn2, ack2) = generate_mock_irn("27AABCS1429B1Z5", "INV/26-27/002", "2026-11-15");
    let v2 = Voucher {
        id: "v_2".into(),
        voucher_type: VoucherType::Sales,
        voucher_number: "INV/26-27/002".into(),
        date: "2026-11-15".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_cust_ka".into(),
        sales_or_purchase_ledger_id: "l_sales".into(),
        place_of_supply: "Karnataka".into(),
        place_of_supply_code: "29".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_cust_ka".into(), drcr: DrCr::Dr, amount: 28_910.0, cost_centre: "Sales & Marketing".into() },
            VoucherLedgerEntry { ledger_id: "l_sales".into(), drcr: DrCr::Cr, amount: 24_500.0, cost_centre: "Sales & Marketing".into() },
            VoucherLedgerEntry { ledger_id: "l_igst".into(), drcr: DrCr::Cr, amount: 4_410.0, cost_centre: String::new() },
        ],
        items: vec![
            VoucherItemLine {
                stock_item_id: "item_2".into(),
                description: "LaserJet Pro Network Printer".into(),
                hsn_sac: "84433210".into(),
                godown: "Mumbai Warehouse".into(),
                qty: 1.0,
                unit: "NOS".into(),
                rate: 24_500.0,
                discount_pct: 0.0,
                taxable_value: 24_500.0,
                gst_rate: 18.0,
                cgst: 0.0,
                sgst: 0.0,
                igst: 4_410.0,
                cess: 0.0,
                total: 28_910.0,
            },
        ],
        total_taxable: 24_500.0,
        total_cgst: 0.0,
        total_sgst: 0.0,
        total_igst: 4_410.0,
        total_cess: 0.0,
        grand_total: 28_910.0,
        narration: "Inter-state sale to Kaveri Retail Hub, Bengaluru".into(),
        irn: irn2,
        ack_no: ack2,
        ack_date: "2026-11-15".into(),
        eway_bill_no: String::new(),
        bank_account_id: "bank_1".into(),
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: 0.0,
    };

    let v3 = Voucher {
        id: "v_3".into(),
        voucher_type: VoucherType::Purchase,
        voucher_number: "PUR/26-27/001".into(),
        date: "2026-11-05".into(),
        mode: VoucherMode::ItemInvoice,
        party_ledger_id: "l_supp_mh".into(),
        sales_or_purchase_ledger_id: "l_purchase".into(),
        place_of_supply: "Maharashtra".into(),
        place_of_supply_code: "27".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_purchase".into(), drcr: DrCr::Dr, amount: 104_000.0, cost_centre: "Head Office".into() },
            VoucherLedgerEntry { ledger_id: "l_cgst".into(), drcr: DrCr::Dr, amount: 9_360.0, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_sgst".into(), drcr: DrCr::Dr, amount: 9_360.0, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_supp_mh".into(), drcr: DrCr::Cr, amount: 122_720.0, cost_centre: String::new() },
        ],
        items: vec![
            VoucherItemLine {
                stock_item_id: "item_1".into(),
                description: "ThinkPad Enterprise Laptop".into(),
                hsn_sac: "84713010".into(),
                godown: "Main Location".into(),
                qty: 2.0,
                unit: "NOS".into(),
                rate: 52_000.0,
                discount_pct: 0.0,
                taxable_value: 104_000.0,
                gst_rate: 18.0,
                cgst: 9_360.0,
                sgst: 9_360.0,
                igst: 0.0,
                cess: 0.0,
                total: 122_720.0,
            },
        ],
        total_taxable: 104_000.0,
        total_cgst: 9_360.0,
        total_sgst: 9_360.0,
        total_igst: 0.0,
        total_cess: 0.0,
        grand_total: 122_720.0,
        narration: "Purchased 2 Laptops from Apex Hardware Distributors".into(),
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
        round_off: 0.0,
    };

    let v4 = Voucher {
        id: "v_4".into(),
        voucher_type: VoucherType::Receipt,
        voucher_number: "RCT/26-27/001".into(),
        date: "2026-11-18".into(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: "l_cust_mh".into(),
        sales_or_purchase_ledger_id: "l_hdfc".into(),
        place_of_supply: "Maharashtra".into(),
        place_of_supply_code: "27".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_hdfc".into(), drcr: DrCr::Dr, amount: 100_000.0, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: "l_cust_mh".into(), drcr: DrCr::Cr, amount: 100_000.0, cost_centre: String::new() },
        ],
        items: Vec::new(),
        total_taxable: 100_000.0,
        total_cgst: 0.0,
        total_sgst: 0.0,
        total_igst: 0.0,
        total_cess: 0.0,
        grand_total: 100_000.0,
        narration: "Part payment received via NEFT/UPI".into(),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: "bank_1".into(),
        cheque_no: "UTR998123".into(),
        reconciled_date: Some("2026-11-19".into()),
        bank_ref: "HDFC-NEFT-998123".into(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: 0.0,
    };

    let v5 = Voucher {
        id: "v_5".into(),
        voucher_type: VoucherType::Payment,
        voucher_number: "PMT/26-27/001".into(),
        date: "2026-11-20".into(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: "l_rent".into(),
        sales_or_purchase_ledger_id: "l_hdfc".into(),
        place_of_supply: "Maharashtra".into(),
        place_of_supply_code: "27".into(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![
            VoucherLedgerEntry { ledger_id: "l_rent".into(), drcr: DrCr::Dr, amount: 35_000.0, cost_centre: "Head Office".into() },
            VoucherLedgerEntry { ledger_id: "l_hdfc".into(), drcr: DrCr::Cr, amount: 35_000.0, cost_centre: String::new() },
        ],
        items: Vec::new(),
        total_taxable: 35_000.0,
        total_cgst: 0.0,
        total_sgst: 0.0,
        total_igst: 0.0,
        total_cess: 0.0,
        grand_total: 35_000.0,
        narration: "Office rent paid for Nov 2026".into(),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: "bank_1".into(),
        cheque_no: "CHQ-00412".into(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: 0.0,
    };

    c1.vouchers = vec![v1, v2, v3, v4, v5];
    c1.edit_logs.push(EditLogEntry {
        timestamp: "2026-11-10 10:15:00".into(),
        action: "CREATE".into(),
        entity_type: "Sales Voucher".into(),
        entity_id: "INV/26-27/001".into(),
        summary: "Created GST Sales Invoice Rs. 160,480.00".into(),
        user: "admin".into(),
    });

    let mut c2 = create_blank_company(
        "comp_2",
        "Narmada Traders LLP",
        "Karnataka",
        "29",
        "29AADFN7712K1Z8",
    );
    c2.addresses = vec!["74, MG Road, Bengaluru".into()];
    c2.bank_accounts.push(BankAccount {
        id: "bank_2".into(),
        bank_name: "ICICI Bank".into(),
        account_holder: "Narmada Traders LLP".into(),
        account_number: "004405009182".into(),
        ifsc_code: "ICIC0000044".into(),
        branch: "MG Road Bengaluru".into(),
        account_type: BankAccountType::Current,
        upi_id: "narmadatraders@icici".into(),
        upi_merchant_name: "Narmada Traders".into(),
        is_default: true,
        cheque_printing_enabled: true,
        opening_balance: 180_000.0,
        portal_url: "https://infinity.icicibank.com".into(),
        cheque_books: Vec::new(),
    });

    WorkspaceData {
        companies: vec![c1, c2],
        active_company_id: "comp_1".into(),
        group_companies: vec![GroupCompany {
            id: "grp_1".into(),
            name: "Ganesh & Narmada Consolidated".into(),
            member_company_ids: vec!["comp_1".into(), "comp_2".into()],
        }],
        shortcuts: default_shortcuts(),
        default_export_dir: String::new(),
        theme: crate::theme_engine::ThemeConfig::default(),
    }
}

pub fn workspace_file_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("in", "tcraft", "tcraft") {
        let dir = proj.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("workspace.json")
    } else {
        PathBuf::from("workspace.json")
    }
}

pub fn load_workspace() -> WorkspaceData {
    let db_path = crate::sqlite_store::sqlite_db_path();
    if let Ok(Some(ws)) = crate::sqlite_store::load_workspace_from_sqlite(&db_path) {
        return ws;
    }

    let p = workspace_file_path();
    let ws = if let Ok(text) = fs::read_to_string(&p) {
        if let Ok(ws) = serde_json::from_str::<WorkspaceData>(&text) {
            if !ws.companies.is_empty() {
                ws
            } else {
                create_default_workspace()
            }
        } else {
            create_default_workspace()
        }
    } else {
        create_default_workspace()
    };
    let _ = crate::sqlite_store::save_workspace_to_sqlite(&db_path, &ws);
    ws
}

pub fn save_workspace(ws: &WorkspaceData) -> Result<(), String> {
    let db_path = crate::sqlite_store::sqlite_db_path();
    crate::sqlite_store::save_workspace_to_sqlite(&db_path, ws)
}

pub fn create_company_backup(company: &Company, dir: &std::path::Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let safe_name: String = company
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let path = dir.join(format!("TCraft_Backup_{}_{}.json", safe_name, ts));
    let json = serde_json::to_string_pretty(company).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn restore_company_backup(path: &std::path::Path) -> Result<Company, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut comp: Company = serde_json::from_str(&text).map_err(|e| format!("Invalid backup file: {}", e))?;
    // Assign a fresh ID if needed or keep existing; caller can deduplicate IDs
    if comp.id.trim().is_empty() {
        comp.id = format!("comp_{}", chrono::Utc::now().timestamp_millis());
    }
    Ok(comp)
}

pub fn export_report_as_json<T: serde::Serialize>(
    report: &T,
    report_name: &str,
    dir: &std::path::Path,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let path = dir.join(format!("{}_{}.json", report_name, ts));
    let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_company_backup_and_restore() {
        let comp = create_blank_company("c_bk", "Backup Test Co", "Karnataka", "29", "29AABCT1234F1Z5");
        let tmp = std::env::temp_dir().join("tcraft_backup_test");
        let path = create_company_backup(&comp, &tmp).unwrap();
        assert!(path.exists());
        let restored = restore_company_backup(&path).unwrap();
        assert_eq!(restored.name, "Backup Test Co");
        let _ = fs::remove_file(&path);
    }
}
