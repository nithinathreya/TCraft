pub mod alt_uom;
pub mod backup_recovery;
pub mod banking_ops;
pub mod cash_flow;
pub mod cheque_print;
pub mod cost_categories;
pub mod credit_msme;
pub mod cross_search;
pub mod edit_log_diff;
pub mod erp_xml_import;
pub mod exceptions;
pub mod forex_adj;
pub mod gst_annual;
pub mod gst_recon;
pub mod gst_recon_ext;
pub mod job_work;
pub mod multi_gstin;
pub mod notifications;
pub mod nsdl_pt;
pub mod oauth_mail;
pub mod payroll_engine;
pub mod payroll_statutory;
pub mod price_lists;
pub mod scenarios;
pub mod stock_analytics;
pub mod tds_fvu;
pub mod valuation;
pub mod voucher_class;

pub use alt_uom::*;
pub use backup_recovery::*;
pub use banking_ops::*;
pub use cash_flow::*;
pub use cheque_print::*;
pub use cost_categories::*;
pub use credit_msme::*;
pub use cross_search::*;
pub use edit_log_diff::*;
pub use erp_xml_import::*;
pub use exceptions::*;
pub use forex_adj::*;
pub use gst_annual::*;
pub use gst_recon::*;
pub use gst_recon_ext::*;
pub use job_work::*;
pub use multi_gstin::*;
pub use notifications::*;
pub use nsdl_pt::*;
pub use oauth_mail::*;
pub use payroll_engine::*;
pub use payroll_statutory::*;
pub use price_lists::*;
pub use scenarios::*;
pub use stock_analytics::*;
pub use tds_fvu::*;
pub use valuation::*;
pub use voucher_class::*;

/// Formula-injection guard for CSV/spreadsheet text cells.
pub fn sanitize_csv_cell(raw: &str) -> String {
    let trimmed = raw.replace('"', "\"\"");
    let first = trimmed.chars().next();
    let safe = if matches!(first, Some('=' | '+' | '-' | '@')) {
        format!("'{trimmed}")
    } else {
        trimmed
    };
    if safe.contains(',') || safe.contains('"') || safe.contains('\n') {
        format!("\"{safe}\"")
    } else {
        safe
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use rust_decimal::Decimal;
    use std::collections::BTreeMap;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    #[test]
    fn test_credit_limit_hard_block_and_warning() {
        assert_eq!(
            check_party_credit_limit(d("80000"), d("15000"), d("100000"), true),
            CreditCheckResult::Allowed
        );
        assert_eq!(
            check_party_credit_limit(d("80000"), d("25000"), d("100000"), false),
            CreditCheckResult::Warning {
                projected_balance: d("105000"),
                limit: d("100000")
            }
        );
        assert_eq!(
            check_party_credit_limit(d("80000"), d("25000"), d("100000"), true),
            CreditCheckResult::Blocked {
                projected_balance: d("105000"),
                limit: d("100000")
            }
        );
    }

    #[test]
    fn test_msme_43bh_15_vs_45_day_disallowance() {
        let bill_dt = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert_eq!(
            evaluate_msme_43bh("Micro", false, bill_dt, NaiveDate::from_ymd_opt(2026, 1, 16).unwrap(), d("5000")),
            Msme43bhStatus::WithinDueDate {
                due_date: NaiveDate::from_ymd_opt(2026, 1, 16).unwrap(),
                days_left: 0
            }
        );
        assert_eq!(
            evaluate_msme_43bh("Small", false, bill_dt, NaiveDate::from_ymd_opt(2026, 1, 20).unwrap(), d("5000")),
            Msme43bhStatus::DisallowedOverdue {
                due_date: NaiveDate::from_ymd_opt(2026, 1, 16).unwrap(),
                overdue_days: 4
            }
        );
        assert_eq!(
            evaluate_msme_43bh("Micro", true, bill_dt, NaiveDate::from_ymd_opt(2026, 2, 10).unwrap(), d("5000")),
            Msme43bhStatus::WithinDueDate {
                due_date: NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
                days_left: 5
            }
        );
        assert_eq!(
            evaluate_msme_43bh("Medium", false, bill_dt, NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(), d("5000")),
            Msme43bhStatus::NotApplicable
        );
    }

    #[test]
    fn test_scenario_provisional_pnl_leaves_actual_books_untouched() {
        let scenario = ErpScenario {
            id: "sc_1".into(),
            name: "Board Forecast".into(),
            include_actuals: true,
            include_kinds: vec![ScenarioVoucherKind::ReversingJournal, ScenarioVoucherKind::Memorandum],
        };
        let v = vec![
            ScenarioVoucher {
                id: "v1".into(),
                kind: ScenarioVoucherKind::ReversingJournal,
                revenue_delta: d("0"),
                expense_delta: d("25000"),
            },
            ScenarioVoucher {
                id: "v2".into(),
                kind: ScenarioVoucherKind::Memorandum,
                revenue_delta: d("60000"),
                expense_delta: d("0"),
            },
            ScenarioVoucher {
                id: "v3".into(),
                kind: ScenarioVoucherKind::Optional,
                revenue_delta: d("99999"),
                expense_delta: d("0"),
            },
        ];
        let res = compute_scenario_pnl(&scenario, d("500000"), d("300000"), &v);
        assert_eq!(res.total_revenue, d("560000.00"));
        assert_eq!(res.total_expense, d("325000.00"));
        assert_eq!(res.net_profit, d("235000.00"));
    }

    #[test]
    fn test_fifo_vs_lifo_vs_weighted_avg_with_actual_billed_qty() {
        let moves = vec![
            StockLotMove {
                is_inward: true,
                actual_qty: d("11"), // 10 + 1 Free
                billed_qty: d("10"),
                unit_rate: d("110"), // line value = 1100, eff_rate = 100.0000
            },
            StockLotMove {
                is_inward: true,
                actual_qty: d("10"),
                billed_qty: d("10"),
                unit_rate: d("200"), // line value = 2000
            },
            StockLotMove {
                is_inward: false,
                actual_qty: d("11"),
                billed_qty: d("11"),
                unit_rate: d("0"),
            },
        ];
        assert_eq!(compute_stock_valuation(StockValuationMethod::Fifo, &moves), (d("10"), d("2000.00")));
        assert_eq!(compute_stock_valuation(StockValuationMethod::Lifo, &moves), (d("10"), d("1000.00")));
        let (wq, wv) = compute_stock_valuation(StockValuationMethod::WeightedAverage, &moves);
        assert_eq!(wq, d("10"));
        assert!(wv > d("1400") && wv < d("1550"));
    }

    #[test]
    fn test_connected_banking_single_and_daily_limits() {
        assert_eq!(validate_bank_payment_limit(d("40000"), d("10000"), d("50000"), d("100000")), PaymentLimitDecision::Approved);
        assert_eq!(
            validate_bank_payment_limit(d("60000"), d("0"), d("50000"), d("100000")),
            PaymentLimitDecision::ExceedsSingleLimit { amount: d("60000"), limit: d("50000") }
        );
        assert_eq!(
            validate_bank_payment_limit(d("40000"), d("70000"), d("50000"), d("100000")),
            PaymentLimitDecision::ExceedsDailyLimit { projected_daily: d("110000"), limit: d("100000") }
        );
    }

    #[test]
    fn test_epf_ecr_format_and_statutory_cap() {
        let line = format_epf_ecr_line(&EpfEcrRow {
            uan: "100123456789".into(),
            member_name: "Asha Rao".into(),
            gross_wages: d("25000"),
            epf_wages: d("20000"),
            ncp_days: 0,
        });
        // ee = 2400 (12% of 20k), eps = 1250 (8.33% of capped 15k), er_diff = 1150
        assert_eq!(line, "100123456789#~#Asha Rao#~#25000#~#20000#~#15000#~#15000#~#2400#~#1250#~#1150#~#0#~#0");
    }

    #[test]
    fn test_voucher_class_cost_split_and_forex_balance() {
        let vc = VoucherClass {
            id: "vc1".into(),
            voucher_type: "Sales".into(),
            name: "GST Intra".into(),
            default_party_group: None,
            auto_ledgers: vec![
                VoucherClassLine { ledger_id: "cgst".into(), calc_mode: AutoLedgerCalcMode::PercentOnSubtotal, rate: d("9") },
                VoucherClassLine { ledger_id: "sgst".into(), calc_mode: AutoLedgerCalcMode::PercentOnSubtotal, rate: d("9") },
                VoucherClassLine { ledger_id: "rnd".into(), calc_mode: AutoLedgerCalcMode::RoundOff, rate: d("0") },
            ],
        };
        let entries = compute_voucher_class_entries(&vc, d("1000.33"));
        assert_eq!(entries[0].1, d("90.03"));
        assert_eq!(entries[1].1, d("90.03"));
        assert_eq!(entries[2].1, d("-0.39"));

        let cc = CostCentreClass {
            id: "cc1".into(),
            category_id: "cat1".into(),
            name: "Split".into(),
            rules: vec![
                CostCentreAllocationRule { cost_centre_id: "eng".into(), percentage: d("60") },
                CostCentreAllocationRule { cost_centre_id: "ops".into(), percentage: d("40") },
            ],
        };
        let split = allocate_by_cost_class(&cc, d("100.01")).unwrap();
        assert_eq!(split[0].1 + split[1].1, d("100.01"));

        let fx = compute_forex_adjustment_journal("usd_cust", "fx_gl", d("1000"), d("83.00"), d("84.50"), true).unwrap();
        assert_eq!(fx[0].debit + fx[1].debit, fx[0].credit + fx[1].credit);
    }

    #[test]
    fn test_gst_ims_mrp_tds_ageing_payroll_diff_and_xml() {
        assert_eq!(extract_taxable_from_mrp(d("118"), d("18")), (d("100.00"), d("18.00")));
        let ims = reconcile_gstr2b_ims(&[ImsRecord {
            id: "r1".into(),
            invoice_type: "B2B".into(),
            supplier_gstin: "27ABCDE1234F1Z5".into(),
            invoice_no: "INV1".into(),
            portal_taxable: d("1000"),
            portal_tax_total: d("180"),
            books_tax_total: Some(d("180")),
            action: ImsAction::Accept,
            declared_itc_reduction: d("30"),
        }]);
        assert_eq!(ims.eligible_itc, d("150.00"));

        let csv = format_tds_fvu_csv(TdsReturnType::Form26Q, &[TdsDeducteeRow {
            pan: "ABCDE1234F".into(),
            name: "=MALICIOUS".into(),
            section: "194C".into(),
            gross_amount: d("50000"),
            tds_deducted: d("1000"),
            challan_no: "CH01".into(),
        }]);
        assert!(csv.contains("'=MALICIOUS"));

        let as_of = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        let age = compute_stock_ageing_buckets(
            &[
                (NaiveDate::from_ymd_opt(2026, 5, 20).unwrap(), d("100")),
                (NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), d("400")),
            ],
            as_of,
        );
        assert_eq!(age.total(), d("500.00"));
        assert_eq!(age.days_over_90, d("400.00"));

        let pay = compute_payroll_summary(
            &[
                PayHead { id: "b".into(), name: "Basic".into(), head_type: PayHeadType::Earning, calc_type: PayHeadCalcType::FlatRate, rate: d("30000") },
                PayHead { id: "pf".into(), name: "PF EE".into(), head_type: PayHeadType::Deduction, calc_type: PayHeadCalcType::PercentOfBase, rate: d("12") },
            ],
            d("30000"),
            d("30"),
            d("30"),
        );
        assert_eq!(pay.net_pay, d("26400.00"));

        let mut b = BTreeMap::new();
        b.insert("total".into(), "100".into());
        let mut a = BTreeMap::new();
        a.insert("total".into(), "150".into());
        assert_eq!(compute_version_diff(&b, &a).len(), 1);

        let xml = r#"<ENVELOPE><GROUP NAME="G1"/><LEDGER NAME="L1"/><VOUCHER VCHTYPE="Sales"><AMOUNT>-100.00</AMOUNT><AMOUNT>100.00</AMOUNT></VOUCHER></ENVELOPE>"#;
        let sum = parse_erp_xml_summary(xml);
        assert!(sum.balanced);
        assert_eq!(sum.vouchers_count, 1);

        let cf = compute_cash_flow_indirect(d("1000"), d("500"), d("100"), d("-50"), d("-200"), d("0"));
        assert_eq!(cf.closing_cash, d("1350.00"));
        assert_eq!(compute_funds_flow(&[d("500")], &[d("300")]).net_working_capital_change, d("200.00"));
        assert_eq!(project_cash_flow(d("100"), &[(d("50"), d("20")), (d("10"), d("30"))]), vec![d("130.00"), d("110.00")]);
        assert!(validate_oauth_mail_request(&OAuthMailRequest {
            provider: OAuthMailProvider::Gmail,
            to: "a@b.com".into(),
            subject: "Invoice".into(),
            body: "Attached".into(),
            attachment_name: None,
        }).is_ok());
        assert_eq!(compute_esi_contribution(d("20000")), (d("150"), d("650")));
        assert_eq!(compute_annual_tax_new_regime(d("700000")), d("20000.00"));
        assert_eq!(format_dual_qty(d("24"), &AlternateUom { primary_unit: "Nos".into(), alt_unit: "Box".into(), primary_per_alt: d("12") }), "24 Nos (2 Box)");
        assert_eq!(classify_movement(d("0"), d("10")), MovementClass::NonMoving);
        assert_eq!(compute_itc04_pending_summary(&JobWorkOrder {
            id: "jw1".into(),
            direction: JobWorkDirection::JobWorkOut,
            order_no: "JW-1".into(),
            target_qty: d("100"),
            issued_raw_qty: d("50"),
            consumed_raw_qty: d("30"),
            scrap_qty: d("5"),
            received_finished_qty: d("60"),
        }), Itc04PendingSummary { pending_raw_qty: d("15.0000"), pending_finished_qty: d("40.0000") });
    }

    #[test]
    fn test_cross_company_smartfind_and_report_boost() {
        let mut entries = builtin_report_entries("c1", "Alpha Ltd");
        entries.push(WorkspaceSearchEntry {
            kind: SearchEntityKind::Ledger,
            company_id: "c1".into(),
            company_name: "Alpha Ltd".into(),
            id: "l1".into(),
            title: "Acme Traders".into(),
            subtitle: "Debtors".into(),
        });
        entries.push(WorkspaceSearchEntry {
            kind: SearchEntityKind::Ledger,
            company_id: "c2".into(),
            company_name: "Beta Corp".into(),
            id: "l2".into(),
            title: "Acme Traders".into(),
            subtitle: "Debtors".into(),
        });
        let hits = search_workspace_entries(&entries, "c1", "acme", 10);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].company_id, "c1");
        assert!(hits[0].score > hits[1].score);
        let rep = search_workspace_entries(&entries, "c1", "balance", 5);
        assert_eq!(rep[0].kind, SearchEntityKind::Report);
    }

    #[test]
    fn test_recovery_key_and_os_schedulers() {
        let rk = encode_recovery_key(&[7u8; 20]);
        assert_eq!(rk.len(), 32);
        let sched = BackupScheduleSpec {
            id: "daily1".into(),
            name: "Nightly".into(),
            destination_dir: "/tmp".into(),
            cloud_provider: Some("iCloud".into()),
            frequency: BackupFrequency::DailyAt(22, 30),
            retention_count: 7,
            encrypted: true,
            enabled: true,
        };
        assert!(build_launchd_plist("/usr/local/bin/tcraft", &sched).contains("--run-backup"));
        assert!(build_systemd_timer(&sched).contains("22:30:00"));
    }

    #[test]
    fn test_notifications_snooze_and_aed_sar_entities() {
        let items = vec![
            AppNotification {
                id: "n1".into(),
                title: "Backup overdue".into(),
                message: "24h elapsed".into(),
                severity: NotificationSeverity::Warning,
                target_screen: "CompanySettings".into(),
                read: false,
                snoozed_until_epoch: Some(2000),
            },
            AppNotification {
                id: "n2".into(),
                title: "IMS pending".into(),
                message: "2 invoices".into(),
                severity: NotificationSeverity::Critical,
                target_screen: "GstReturns".into(),
                read: false,
                snoozed_until_epoch: None,
            },
        ];
        assert_eq!(active_unread_count(&items, 1000), 1);
        assert_eq!(active_unread_count(&items, 2500), 2);
        assert_eq!(AED_SYMBOL, "\u{20C3}");
        assert_eq!(SAR_SYMBOL, "\u{20C1}");
        assert_eq!(to_xml_currency_entity("AED"), "&#8387;");
        assert_eq!(to_xml_currency_entity("SAR"), "&#8385;");
        assert_eq!(to_json_currency_escape("AED"), "\\u20c3");
        assert_eq!(to_json_currency_escape("SAR"), "\\u20c1");
    }

    #[test]
    fn test_ims_mandatory_remarks_gstr3b_joint_cancel_and_duplicates() {
        assert!(validate_ims_action_and_itc(ImsAction::Pending, d("180"), d("180"), "").is_err());
        assert!(validate_ims_action_and_itc(ImsAction::Accept, d("180"), d("200"), "ok").is_err());
        assert_eq!(validate_ims_action_and_itc(ImsAction::Accept, d("180"), d("150"), "").unwrap(), d("30.00"));
        let json = build_gstr3b_portal_json("29ABCDE1234F1Z5", "122026", d("1000"), d("180"), d("180"), d("30"));
        assert!(json.contains("\"itc_avl\":\"150.00\""));
        let jc = cancel_voucher_and_statutory("v1", true, true, CancelReasonCode::Duplicate, "Entered twice").unwrap();
        assert!(jc.irn_cancelled && jc.ewb_cancelled && jc.reason_code == 1);
        let dups = detect_gst_uncertain_vouchers(&[
            ("v1".into(), "27AAA".into(), "INV-1".into(), "8501".into()),
            ("v2".into(), "27AAA".into(), "INV-1".into(), "".into()),
        ]);
        assert_eq!(dups.len(), 2);
    }

    #[test]
    fn test_pt_slabs_nsdl_fvu_and_cts2010_cheques() {
        assert_eq!(compute_professional_tax("KA", d("30000"), 1), d("200"));
        assert_eq!(compute_professional_tax("MH", d("30000"), 2), d("300"));
        let fvu = build_nsdl_fvu_records("26Q", "BLRA12345B", "Q3", "2026-27", &[("ABCDE1234F", "194C", d("50000"), d("1000"))]);
        assert_eq!(fvu.len(), 3);
        assert!(fvu[0].contains("^BH^") && fvu[1].contains("^CD^") && fvu[2].contains("^DD^"));
        let chq = cts2010_preset("HDFC");
        assert_eq!(chq.width_mm, 203);
        assert_eq!(project_pdc_bank_balance(d("10000"), d("5000"), d("3000")), d("12000.00"));
    }
}
