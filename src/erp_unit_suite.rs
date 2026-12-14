//! Deterministic unit & E2E verification suite from `tcraft_erp_unit_test_suite.md`.
//! Uses exact `rust_decimal::Decimal` arithmetic and Kaveri Precision Components (`CMP-01`) fixtures.

use rust_decimal::prelude::*;
use rust_decimal::Decimal;
use tcraft_accounting::{
    generate_depreciation_schedule, generate_rcm_self_invoice, BillOfEntry, BillOfEntryLine,
    BooksPurchaseDoc, DepreciationMethod, FixedAsset, Gstr2bMatchStatus, Gstr2bMatcher,
    Gstr2bRecord,
};
use tcraft_core::{
    authorize, compute_period_key, convert_qty, generate_totp_code, record_diff, verify_totp_code,
    DocumentSequence, ErpError, ModelPermission, PermissionAction, RecordRule, RecordScope,
    SequenceResetPolicy, UomCategory, UomConversion,
};
use tcraft_hr::{
    check_department_leave_threshold, check_vehicle_contract_expiry, ContractExpiryAlert,
    LeaveRequest, LeaveState, VehicleContract,
};
use tcraft_inventory::{
    parse_gs1_128, sort_quants_for_removal, RemovalStrategy, StockLotSerial, StockQuant,
    TrackingType,
};
use tcraft_marketing::{
    count_sms_segments, rewrite_links_and_inject_pixel, sign_unsubscribe_hmac,
    verify_unsubscribe_hmac, SmsEncoding,
};
use tcraft_mrp::{
    execute_unbuild, explode_bom_checked, split_mo, BillOfMaterial, BomLine, ManufacturingOrder,
    MoState, UnbuildOrder,
};
use tcraft_pos::{diff_cart_for_kot, KotItem};
use tcraft_projects::{
    bill_timesheets_to_so_lines, is_task_blocked, ProjectTask, TaskPriority, TimesheetEntry,
};
use tcraft_purchase::{
    approve_three_way_match_override, compute_three_way_match, MatchStatus, PoState, PurchaseOrder,
    PurchaseOrderLine,
};

macro_rules! dec {
    ($v:literal) => {
        Decimal::from_str_exact($v).expect("valid decimal literal")
    };
}

#[test]
fn test_decimal_gst_rounding_zero_float_drift() {
    let qty = dec!("3");
    let unit_price = dec!("333.33");
    let taxable =
        (qty * unit_price).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    assert_eq!(taxable, dec!("999.99"));
    let cgst =
        (taxable * dec!("0.09")).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    let sgst =
        (taxable * dec!("0.09")).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    assert_eq!(cgst, dec!("90.00"));
    assert_eq!(sgst, dec!("90.00"));
    let grand = taxable + cgst + sgst;
    assert_eq!(grand, dec!("1179.99"));

    let mut total = Decimal::ZERO;
    for _ in 0..10_000 {
        total += grand;
    }
    assert_eq!(total, dec!("11799900.00"));
}

#[test]
fn test_mfa_totp_valid_and_expired_code() {
    let secret = b"JBSWY3DPEHPK3PXP";
    let t = 1_776_000_000u64;
    let code = generate_totp_code(secret, t);
    assert_eq!(code.len(), 6);
    assert!(verify_totp_code(secret, &code, t, 1));
    assert!(verify_totp_code(secret, &code, t + 29, 1));
    assert!(!verify_totp_code(secret, &code, t + 90, 1));
}

#[test]
fn test_rbac_model_permission_and_record_rule_isolation() {
    let perms = vec![
        ModelPermission {
            id: "mp_aud".into(),
            role: "Auditor".into(),
            model: "crm.lead".into(),
            can_read: true,
            can_create: false,
            can_write: false,
            can_delete: false,
            can_post: false,
        },
        ModelPermission {
            id: "mp_sls".into(),
            role: "SalesUser".into(),
            model: "crm.lead".into(),
            can_read: true,
            can_create: true,
            can_write: true,
            can_delete: false,
            can_post: false,
        },
    ];
    let rules = vec![RecordRule {
        id: "rr_sls_own".into(),
        name: "Own leads only".into(),
        model: "crm.lead".into(),
        scope: RecordScope::Owner,
    }];
    assert!(matches!(
        authorize(
            &perms,
            &rules,
            "Auditor",
            "crm.lead",
            PermissionAction::Write,
            Some("USR-SLS"),
            Some("USR-AUD"),
            None,
            None,
        ),
        Err(ErpError::AccessDenied(_))
    ));
    assert!(authorize(
        &perms,
        &rules,
        "SalesUser",
        "crm.lead",
        PermissionAction::Read,
        Some("USR-SLS"),
        Some("USR-SLS"),
        None,
        None,
    )
    .is_ok());
    assert!(authorize(
        &perms,
        &rules,
        "SalesUser",
        "crm.lead",
        PermissionAction::Read,
        Some("USR-ADM"),
        Some("USR-SLS"),
        None,
        None,
    )
    .is_err());
}

#[test]
fn test_gapless_sequence_fy_reset_and_uom_conversion() {
    let mut seq = DocumentSequence {
        id: "seq_inv".into(),
        code: "INV".into(),
        name: "Sales Invoice".into(),
        prefix: "KPC/".into(),
        suffix: String::new(),
        padding: 4,
        next_number: 1,
        reset_policy: SequenceResetPolicy::FiscalYear,
        gapless: true,
    };
    let mut last_key = String::new();
    assert_eq!(
        compute_period_key("2026-04-01", SequenceResetPolicy::FiscalYear),
        "FY2026-27"
    );
    let n1 = seq.next_number_for_date("2026-04-01", &mut last_key);
    assert_eq!(n1, "KPC/0001");
    let n2 = seq.next_number_for_date("2026-04-02", &mut last_key);
    assert_eq!(n2, "KPC/0002");
    let n3 = seq.next_number_for_date("2027-04-01", &mut last_key);
    assert_eq!(n3, "KPC/0001");

    let cats = vec![
        UomCategory {
            id: "c_wt".into(),
            name: "Weight".into(),
            base_uom: "KG".into(),
        },
        UomCategory {
            id: "c_un".into(),
            name: "Units".into(),
            base_uom: "PCS".into(),
        },
    ];
    let convs = vec![
        UomConversion {
            id: "u1".into(),
            category_id: "c_wt".into(),
            from_uom: "TON".into(),
            to_uom: "KG".into(),
            factor: dec!("1000"),
        },
        UomConversion {
            id: "u2".into(),
            category_id: "c_un".into(),
            from_uom: "DOZEN".into(),
            to_uom: "PCS".into(),
            factor: dec!("12"),
        },
    ];
    assert_eq!(
        convert_qty(dec!("2.5"), "TON", "KG", &cats, &convs).unwrap(),
        dec!("2500")
    );
    assert_eq!(
        convert_qty(dec!("3"), "DOZEN", "PCS", &cats, &convs).unwrap(),
        dec!("36")
    );
    assert!(matches!(
        convert_qty(dec!("1"), "KG", "PCS", &cats, &convs),
        Err(ErpError::IncompatibleUom { .. })
    ));

    let old = serde_json::json!({ "credit_limit": "500000" });
    let new = serde_json::json!({ "credit_limit": "750000" });
    let diff = record_diff("Partner", "PRT-APEX", &old, &new, "USR-ADM", "2026-04-10 10:00")
        .expect("diff generated");
    assert!(diff.field_diffs_json.contains("credit_limit"));
    assert!(diff.field_diffs_json.contains("750000"));
}

#[test]
fn test_fixed_asset_linear_gstr2b_rcm_and_boe() {
    let mut fa = FixedAsset {
        id: "FA-01".into(),
        name: "CNC Lathe".into(),
        code: "FA-01".into(),
        category: "Plant & Machinery".into(),
        acquisition_date: "2026-04-01".into(),
        original_value: dec!("120000"),
        salvage_value: dec!("12000"),
        method: DepreciationMethod::Linear,
        useful_life_months: 36,
        asset_ledger_id: "l_fa".into(),
        depreciation_ledger_id: "l_acc".into(),
        expense_ledger_id: "l_dep".into(),
        disposed: false,
        disposal_date: None,
        disposal_proceeds: Decimal::ZERO,
        depreciation_lines: Vec::new(),
    };
    generate_depreciation_schedule(&mut fa);
    assert_eq!(fa.depreciation_lines.len(), 36);
    assert_eq!(fa.depreciation_lines[0].amount, dec!("3000.00"));
    assert_eq!(fa.depreciation_lines[11].accumulated, dec!("36000.00"));
    assert_eq!(fa.depreciation_lines[11].book_value, dec!("84000.00"));

    let books = vec![
        BooksPurchaseDoc {
            voucher_id: "v1".into(),
            invoice_no: "INV-1".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_date: "2026-04-10".into(),
            taxable_value: dec!("50000"),
            total_tax: dec!("9000"),
        },
        BooksPurchaseDoc {
            voucher_id: "v2".into(),
            invoice_no: "INV-2".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_date: "2026-04-11".into(),
            taxable_value: dec!("50000"),
            total_tax: dec!("9000"),
        },
        BooksPurchaseDoc {
            voucher_id: "v3".into(),
            invoice_no: "INV-3".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_date: "2026-04-12".into(),
            taxable_value: dec!("50000"),
            total_tax: dec!("9000"),
        },
        BooksPurchaseDoc {
            voucher_id: "v4".into(),
            invoice_no: "INV-4".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_date: "2026-04-13".into(),
            taxable_value: dec!("10000"),
            total_tax: dec!("1800"),
        },
    ];
    let g2b = vec![
        Gstr2bRecord {
            id: "g1".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_no: "INV-1".into(),
            invoice_date: "2026-04-10".into(),
            taxable_value: dec!("50000"),
            cgst: dec!("4500"),
            sgst: dec!("4500"),
            igst: Decimal::ZERO,
            itc_eligible: true,
        },
        Gstr2bRecord {
            id: "g2".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_no: "INV-2".into(),
            invoice_date: "2026-04-11".into(),
            taxable_value: dec!("50000.40"),
            cgst: dec!("4500"),
            sgst: dec!("4500"),
            igst: Decimal::ZERO,
            itc_eligible: true,
        },
        Gstr2bRecord {
            id: "g3".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_no: "INV-3".into(),
            invoice_date: "2026-04-12".into(),
            taxable_value: dec!("48500"),
            cgst: dec!("4365"),
            sgst: dec!("4365"),
            igst: Decimal::ZERO,
            itc_eligible: true,
        },
        Gstr2bRecord {
            id: "g5".into(),
            supplier_gstin: "27AABCD5544M1Z8".into(),
            supplier_name: "Deccan".into(),
            invoice_no: "INV-5".into(),
            invoice_date: "2026-04-14".into(),
            taxable_value: dec!("20000"),
            cgst: dec!("1800"),
            sgst: dec!("1800"),
            igst: Decimal::ZERO,
            itc_eligible: true,
        },
    ];
    let rows = Gstr2bMatcher::reconcile(&g2b, &books, dec!("1.00"));
    assert_eq!(rows.iter().filter(|r| r.status == Gstr2bMatchStatus::Matched).count(), 2);
    assert_eq!(rows.iter().filter(|r| r.status == Gstr2bMatchStatus::ValueMismatch).count(), 1);
    assert_eq!(rows.iter().filter(|r| r.status == Gstr2bMatchStatus::MissingIn2B).count(), 1);
    assert_eq!(rows.iter().filter(|r| r.status == Gstr2bMatchStatus::MissingInBooks).count(), 1);

    let rcm = generate_rcm_self_invoice("RCM/001", "2026-04-10", "Unregistered GTA", dec!("10000"), dec!("5"));
    assert_eq!(rcm.rcm_input_itc, dec!("500.00"));

    let mut boe = BillOfEntry {
        id: "BOE-1".into(),
        boe_number: "BOE/INNSA1/001".into(),
        boe_date: "2026-04-10".into(),
        port_code: "INNSA1".into(),
        supplier_name: "Global Precision GmbH".into(),
        assessable_value: dec!("500000"),
        bcd_amount: Decimal::ZERO,
        sws_amount: Decimal::ZERO,
        igst_amount: Decimal::ZERO,
        total_customs_duty: Decimal::ZERO,
        landed_cost_linked: false,
        items: vec![BillOfEntryLine {
            item_id: "PRD-ROD".into(),
            item_name: "Steel Rod".into(),
            hsn: "7214".into(),
            assessable_value: dec!("500000"),
            bcd_rate: dec!("10"),
            bcd_amount: Decimal::ZERO,
            sws_amount: Decimal::ZERO,
            igst_rate: dec!("18"),
            igst_amount: Decimal::ZERO,
        }],
    };
    boe.recompute_totals();
    assert_eq!(boe.bcd_amount, dec!("50000.00"));
    assert_eq!(boe.sws_amount, dec!("5000.00"));
    assert_eq!(boe.igst_amount, dec!("99900.00"));
    assert_eq!(boe.bcd_amount + boe.sws_amount, dec!("55000.00"));
    assert_eq!(boe.total_customs_duty, dec!("154900.00"));
}

#[test]
fn test_inventory_fefo_and_gs1_128_and_purchase_3way_override() {
    let lots = vec![
        StockLotSerial {
            id: "L-B".into(),
            tracking_type: TrackingType::Lot,
            code: "L-B".into(),
            product_id: "PRD-BRG".into(),
            product_name: "Bearing".into(),
            mfg_date: None,
            best_before: None,
            removal_date: None,
            alert_date: None,
            expiry_date: Some("2026-06-30".into()),
            unit_cost: dec!("200"),
        },
        StockLotSerial {
            id: "L-A".into(),
            tracking_type: TrackingType::Lot,
            code: "L-A".into(),
            product_id: "PRD-BRG".into(),
            product_name: "Bearing".into(),
            mfg_date: None,
            best_before: None,
            removal_date: None,
            alert_date: None,
            expiry_date: Some("2026-05-15".into()),
            unit_cost: dec!("200"),
        },
    ];
    let mut quants = vec![
        StockQuant {
            id: "q1".into(),
            product_id: "PRD-BRG".into(),
            location_id: "LOC-STOCK".into(),
            lot_id: Some("L-B".into()),
            package_id: None,
            quantity: dec!("10"),
            reserved_quantity: Decimal::ZERO,
        },
        StockQuant {
            id: "q2".into(),
            product_id: "PRD-BRG".into(),
            location_id: "LOC-STOCK".into(),
            lot_id: Some("L-A".into()),
            package_id: None,
            quantity: dec!("10"),
            reserved_quantity: Decimal::ZERO,
        },
    ];
    sort_quants_for_removal(&mut quants, &lots, RemovalStrategy::Fefo);
    assert_eq!(quants[0].lot_id.as_deref(), Some("L-A"));

    let gs1 = parse_gs1_128("01089012345678901726123110LOT42A");
    assert_eq!(gs1.gtin.as_deref(), Some("08901234567890"));
    assert_eq!(gs1.expiry_date.as_deref(), Some("2026-12-31"));
    assert_eq!(gs1.lot.as_deref(), Some("LOT42A"));

    let mut po = PurchaseOrder {
        id: "PO-01".into(),
        number: "PO-01".into(),
        state: PoState::PurchaseOrder,
        vendor_id: "PRT-DECCAN".into(),
        vendor_name: "Deccan Steel Pune".into(),
        date_order: "2026-04-01".into(),
        expected_date: "2026-04-10".into(),
        lines: vec![PurchaseOrderLine {
            id: "l1".into(),
            product_id: "PRD-ROD".into(),
            product_name: "Steel Rod 10mm".into(),
            qty_ordered: dec!("100"),
            qty_received: dec!("80"),
            qty_billed: dec!("90"),
            unit_price: dec!("95"),
            tax_rate_pct: dec!("18"),
        }],
        delivery_picking_ids: Vec::new(),
        vendor_bill_ids: Vec::new(),
        dropship_customer_addr: None,
        agreement_id: None,
        match_override_by: None,
    };
    let matches = compute_three_way_match(&[po.clone()]);
    assert_eq!(matches[0].status, MatchStatus::OverBilled);
    assert!(approve_three_way_match_override(&mut po, "SalesUser", "USR-SLS", "reason").is_err());
    assert!(approve_three_way_match_override(&mut po, "Admin", "USR-ADM", "Vendor credit note pending").is_ok());
}

#[test]
fn test_pos_kot_diff_mrp_hr_projects_marketing_suite() {
    // Phase 4: POS Restaurant KOT delta
    let prev = vec![
        KotItem {
            product_name: "Masala Dosa".into(),
            qty: dec!("2"),
            unit_price: dec!("120"),
            category: "Kitchen".into(),
            seat_no: 1,
            notes: String::new(),
        },
        KotItem {
            product_name: "Filter Coffee".into(),
            qty: dec!("1"),
            unit_price: dec!("50"),
            category: "Bar".into(),
            seat_no: 1,
            notes: String::new(),
        },
    ];
    let curr = vec![
        prev[0].clone(),
        KotItem {
            qty: dec!("2"),
            ..prev[1].clone()
        },
    ];
    let diff = diff_cart_for_kot(&curr, &prev);
    assert_eq!(diff.len(), 1);
    assert_eq!(diff[0].product_name, "Filter Coffee");
    assert_eq!(diff[0].qty, dec!("1"));

    // Phase 5: Circular BoM detection, MO split, Unbuild
    let bom_a = BillOfMaterial {
        id: "A".into(),
        code: "BOM-A".into(),
        version: 1,
        product_id: "A".into(),
        product_name: "A".into(),
        bom_type: tcraft_mrp::BomType::Manufacture,
        qty: Decimal::ONE,
        lines: vec![BomLine {
            id: "bl_a".into(),
            component_product_id: "B".into(),
            component_name: "B".into(),
            qty: Decimal::ONE,
            unit_cost: Decimal::TEN,
            variant_rule: None,
        }],
        byproducts: Vec::new(),
        operations: Vec::new(),
        extra_unit_cost: Decimal::ZERO,
    };
    let bom_b = BillOfMaterial {
        id: "B".into(),
        code: "BOM-B".into(),
        version: 1,
        product_id: "B".into(),
        product_name: "B".into(),
        bom_type: tcraft_mrp::BomType::Manufacture,
        qty: Decimal::ONE,
        lines: vec![BomLine {
            id: "bl_b".into(),
            component_product_id: "A".into(),
            component_name: "A".into(),
            qty: Decimal::ONE,
            unit_cost: Decimal::TEN,
            variant_rule: None,
        }],
        byproducts: Vec::new(),
        operations: Vec::new(),
        extra_unit_cost: Decimal::ZERO,
    };
    assert!(explode_bom_checked("A", Decimal::ONE, &[bom_a.clone(), bom_b]).is_err());

    let mut mo = ManufacturingOrder {
        id: "MO-02".into(),
        number: "MO-02".into(),
        bom_id: "A".into(),
        product_id: "PRD-MTR".into(),
        product_name: "5HP Motor".into(),
        qty_to_produce: dec!("10"),
        qty_produced: Decimal::ZERO,
        state: MoState::Confirmed,
        manufacturing_steps: 1,
        scheduled_date: "2026-04-10".into(),
        subcontract_mode: tcraft_mrp::SubcontractMode::None,
        component_lines: Vec::new(),
        work_order_ids: Vec::new(),
        wip_value: Decimal::ZERO,
        backorder_of_id: None,
    };
    let child = split_mo(&mut mo, dec!("4"), "MO-03", "MO-03").expect("split ok");
    assert_eq!(mo.qty_to_produce, dec!("6"));
    assert_eq!(child.qty_to_produce, dec!("4"));
    let mut ub = UnbuildOrder {
        id: "ub1".into(),
        number: "UB-1".into(),
        production_id: "MO-02".into(),
        product_name: "5HP Motor".into(),
        qty: Decimal::ONE,
        state: "Draft".into(),
    };
    let restored = execute_unbuild(&mut ub, &bom_a);
    assert_eq!(ub.state, "Done");
    assert_eq!(restored.len(), 1);

    // Phase 6: Department leave threshold & Fleet expiry
    let existing = vec![LeaveRequest {
        id: "l1".into(),
        employee_id: "E1".into(),
        employee_name: "A".into(),
        leave_type_id: "lt".into(),
        leave_type_name: "CL".into(),
        date_from: "2026-05-10".into(),
        date_to: "2026-05-12".into(),
        days: dec!("3"),
        state: LeaveState::HrApproved,
        reason: "x".into(),
    }];
    let req = LeaveRequest {
        id: "l2".into(),
        employee_id: "E2".into(),
        employee_name: "B".into(),
        leave_type_id: "lt".into(),
        leave_type_name: "CL".into(),
        date_from: "2026-05-11".into(),
        date_to: "2026-05-12".into(),
        days: dec!("2"),
        state: LeaveState::Submitted,
        reason: "y".into(),
    };
    let dept = vec!["E1".to_string(), "E2".to_string(), "E3".to_string()];
    assert!(check_department_leave_threshold(&dept, &existing, &req).is_some());
    let vc = VehicleContract {
        id: "vc1".into(),
        vehicle_name: "Van".into(),
        plate_no: "KA-09-AB-1234".into(),
        contract_type: "Insurance".into(),
        insurer_or_lessor: "ICICI".into(),
        expiry_date: "2026-12-27".into(),
        monthly_cost: dec!("2000"),
        odometer_km: 45200,
    };
    assert_eq!(
        check_vehicle_contract_expiry(&vc, "2026-12-12"),
        ContractExpiryAlert::ExpiringSoon
    );

    // Phase 7: Task dependency block & timesheet double-billing prevention
    let t1 = ProjectTask {
        id: "TASK-01".into(),
        project_id: "PRJ-01".into(),
        parent_task_id: None,
        title: "Prep".into(),
        stage_id: "ps_prog".into(),
        assignees: vec![],
        deadline: None,
        priority: TaskPriority::High,
        tags: vec![],
        planned_hours: dec!("4"),
        effective_hours: dec!("2"),
        blocked_by_ids: vec![],
        subtasks_done: 0,
        subtasks_total: 0,
    };
    let t2 = ProjectTask {
        id: "TASK-02".into(),
        project_id: "PRJ-01".into(),
        parent_task_id: None,
        title: "Ship".into(),
        stage_id: "ps_todo".into(),
        assignees: vec![],
        deadline: None,
        priority: TaskPriority::Normal,
        tags: vec![],
        planned_hours: dec!("4"),
        effective_hours: dec!("0"),
        blocked_by_ids: vec!["TASK-01".into()],
        subtasks_done: 0,
        subtasks_total: 0,
    };
    assert!(is_task_blocked(&t2, &[t1, t2.clone()]));
    let mut ts = vec![TimesheetEntry {
        id: "TS-01".into(),
        employee_id: "EMP-01".into(),
        employee_name: "Aarav".into(),
        project_id: "PRJ-01".into(),
        task_id: "TASK-01".into(),
        date: "2026-04-10".into(),
        hours: dec!("8"),
        hourly_cost: dec!("600"),
        billable: true,
        linked_so_line_id: None,
        validated: true,
        invoiced: false,
    }];
    assert_eq!(bill_timesheets_to_so_lines(&mut ts, "PRJ-01", "SO-01", dec!("2500")).len(), 1);
    assert!(bill_timesheets_to_so_lines(&mut ts, "PRJ-01", "SO-01", dec!("2500")).is_empty());

    // Phase 8: Email UTM rewriting, HMAC unsubscribe & GSM-7 vs Unicode SMS segments
    let html = r#"<a href="https://kaveri.example/catalog">View</a>"#;
    let tracked = rewrite_links_and_inject_pixel(
        html,
        "https://tcraft.local",
        "del_1",
        "email",
        "newsletter",
        "diwali_2026",
    );
    assert!(tracked.contains("/api/mkt/click/del_1"));
    assert!(tracked.contains("/api/mkt/open/del_1"));
    let sig = sign_unsubscribe_hmac("PRT-APEX", b"secret-key");
    assert!(verify_unsubscribe_hmac("PRT-APEX", &sig, b"secret-key"));
    assert!(!verify_unsubscribe_hmac("PRT-APEX", "tampered", b"secret-key"));

    let gsm1 = count_sms_segments(&"A".repeat(160));
    assert_eq!(gsm1.encoding, SmsEncoding::Gsm7);
    assert_eq!(gsm1.segments, 1);
    let gsm2 = count_sms_segments(&"A".repeat(161));
    assert_eq!(gsm2.encoding, SmsEncoding::Gsm7);
    assert_eq!(gsm2.segments, 2);
    let ucs2 = count_sms_segments(&format!("ನಮಸ್ಕಾರ {}", "A".repeat(67)));
    assert_eq!(ucs2.encoding, SmsEncoding::Unicode);
    assert_eq!(ucs2.segments, 2);
}
