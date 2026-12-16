//! SQLite persistence layer storing all TCraft workspace & company data as JSON,
//! with full database JSON export and import capabilities.

use crate::models::{Company, GroupCompany, ShortcutBinding, WorkspaceData};
use directories::ProjectDirs;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub fn sqlite_db_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("in", "tcraft", "tcraft") {
        let dir = proj.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("tcraft.db")
    } else {
        PathBuf::from("tcraft.db")
    }
}

fn open_and_init(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let conn = Connection::open(db_path).map_err(|e| format!("SQLite open error: {}", e))?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA cache_size = -64000;
        PRAGMA temp_store = MEMORY;
        PRAGMA mmap_size = 268435456;
        PRAGMA busy_timeout = 5000;
        CREATE TABLE IF NOT EXISTS workspace_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS companies (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            state TEXT NOT NULL,
            state_code TEXT NOT NULL,
            gstin TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            data_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS ledgers_index (
            company_id TEXT NOT NULL,
            ledger_id TEXT NOT NULL,
            name TEXT NOT NULL,
            group_name TEXT NOT NULL,
            data_json TEXT NOT NULL,
            PRIMARY KEY (company_id, ledger_id)
        );
        CREATE TABLE IF NOT EXISTS vouchers_index (
            company_id TEXT NOT NULL,
            voucher_id TEXT NOT NULL,
            voucher_number TEXT NOT NULL,
            date TEXT NOT NULL,
            voucher_type TEXT NOT NULL,
            grand_total REAL NOT NULL,
            data_json TEXT NOT NULL,
            PRIMARY KEY (company_id, voucher_id)
        );
        CREATE TABLE IF NOT EXISTS migration_state (
            migration_name TEXT PRIMARY KEY,
            last_migrated_rowid INTEGER NOT NULL,
            processed_rows INTEGER NOT NULL,
            total_rows INTEGER NOT NULL,
            status TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| format!("SQLite schema error: {}", e))?;

    let ver: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or(0);
    if ver < 2 {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS partners (
                company_id TEXT NOT NULL,
                id TEXT NOT NULL,
                name TEXT NOT NULL,
                gstin TEXT NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (company_id, id)
            );
            CREATE TABLE IF NOT EXISTS product_variants (
                company_id TEXT NOT NULL,
                id TEXT NOT NULL,
                sku TEXT NOT NULL,
                barcode TEXT NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (company_id, id)
            );
            CREATE TABLE IF NOT EXISTS document_sequences (
                company_id TEXT NOT NULL,
                code TEXT NOT NULL,
                next_number INTEGER NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (company_id, code)
            );
            CREATE TABLE IF NOT EXISTS scheduled_activities (
                company_id TEXT NOT NULL,
                id TEXT NOT NULL,
                entity_type TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                due_date TEXT NOT NULL,
                state TEXT NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (company_id, id)
            );
            CREATE TABLE IF NOT EXISTS chatter_messages (
                company_id TEXT NOT NULL,
                id TEXT NOT NULL,
                entity_type TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (company_id, id)
            );
            PRAGMA user_version = 2;
            ",
        )
        .map_err(|e| format!("SQLite migration v2 error: {}", e))?;
    }
    if ver < 10 {
        conn.execute_batch(
            "
            -- Phase 0: Core Platform
            CREATE TABLE IF NOT EXISTS user_mfa (
                user_id TEXT PRIMARY KEY, totp_secret_enc BLOB NOT NULL,
                mfa_enabled INTEGER NOT NULL DEFAULT 0, recovery_codes_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS model_permissions (
                role TEXT NOT NULL, model TEXT NOT NULL,
                can_read INTEGER NOT NULL, can_create INTEGER NOT NULL,
                can_write INTEGER NOT NULL, can_delete INTEGER NOT NULL, can_post INTEGER NOT NULL,
                PRIMARY KEY (role, model)
            );
            CREATE TABLE IF NOT EXISTS record_rules (
                id TEXT PRIMARY KEY, model TEXT NOT NULL, role TEXT NOT NULL, scope TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS doc_sequences (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, code TEXT NOT NULL,
                prefix TEXT NOT NULL, suffix TEXT NOT NULL DEFAULT '',
                padding INTEGER NOT NULL DEFAULT 5, next_number INTEGER NOT NULL DEFAULT 1,
                reset_policy TEXT NOT NULL, last_reset_key TEXT NOT NULL DEFAULT '',
                gapless INTEGER NOT NULL DEFAULT 0, UNIQUE(company_id, code)
            );
            CREATE TABLE IF NOT EXISTS cron_jobs (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                job_type TEXT NOT NULL, cron_expr TEXT NOT NULL, enabled INTEGER NOT NULL DEFAULT 1,
                last_run_at TEXT, next_run_at TEXT, last_status TEXT, retry_count INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS attachments (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, entity_type TEXT NOT NULL, entity_id TEXT NOT NULL,
                filename TEXT NOT NULL, mime_type TEXT NOT NULL, sha256 TEXT NOT NULL,
                size_bytes INTEGER NOT NULL, storage_path TEXT NOT NULL, uploaded_by TEXT NOT NULL, created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS product_templates (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL, kind TEXT NOT NULL,
                category_id TEXT NOT NULL, base_uom_id TEXT NOT NULL, purchase_uom_id TEXT NOT NULL,
                hsn_sac TEXT, gst_rate TEXT NOT NULL DEFAULT '0', attributes_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS uom_conversions (
                id TEXT PRIMARY KEY, category TEXT NOT NULL, from_uom TEXT NOT NULL,
                to_uom TEXT NOT NULL, factor TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS product_packaging (
                id TEXT PRIMARY KEY, product_id TEXT NOT NULL, name TEXT NOT NULL,
                qty_per_pack TEXT NOT NULL, barcode TEXT
            );

            -- Phase 1: Accounting & India GST
            CREATE TABLE IF NOT EXISTS fiscal_positions (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                country_code TEXT, state_code TEXT, auto_apply INTEGER NOT NULL DEFAULT 0,
                tax_mappings_json TEXT NOT NULL, account_mappings_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS payment_terms (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL, lines_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS analytic_plans (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS analytic_accounts (
                id TEXT PRIMARY KEY, plan_id TEXT NOT NULL, code TEXT NOT NULL, name TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS analytic_distribution_models (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, match_partner_id TEXT,
                match_product_cat TEXT, match_ledger_prefix TEXT, distribution_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS reconciliation_models (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                match_regex TEXT NOT NULL, amount_tolerance TEXT NOT NULL DEFAULT '0',
                auto_ledger_id TEXT NOT NULL, auto_tax_rate TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS fixed_assets (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL, category TEXT NOT NULL,
                acquisition_date TEXT NOT NULL, original_value TEXT NOT NULL, salvage_value TEXT NOT NULL,
                method TEXT NOT NULL, useful_life_months INTEGER NOT NULL,
                asset_ledger_id TEXT NOT NULL, depr_expense_ledger_id TEXT NOT NULL,
                accum_depr_ledger_id TEXT NOT NULL, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS asset_depreciation_lines (
                id TEXT PRIMARY KEY, asset_id TEXT NOT NULL, schedule_date TEXT NOT NULL,
                amount TEXT NOT NULL, posted_voucher_id TEXT
            );
            CREATE TABLE IF NOT EXISTS deferred_schedules (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, kind TEXT NOT NULL,
                source_voucher_id TEXT NOT NULL, total_amount TEXT NOT NULL, start_date TEXT NOT NULL,
                months INTEGER NOT NULL, deferral_ledger_id TEXT NOT NULL,
                target_ledger_id TEXT NOT NULL, lines_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS loan_records (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, lender_name TEXT NOT NULL,
                principal TEXT NOT NULL, annual_rate_pct TEXT NOT NULL, tenure_months INTEGER NOT NULL,
                start_date TEXT NOT NULL, schedule_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS bills_of_entry (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, boe_number TEXT NOT NULL, boe_date TEXT NOT NULL,
                port_code TEXT NOT NULL, supplier_id TEXT NOT NULL, assessable_value TEXT NOT NULL,
                bcd_amount TEXT NOT NULL, sws_amount TEXT NOT NULL, igst_amount TEXT NOT NULL,
                linked_picking_id TEXT, posted_voucher_id TEXT
            );

            -- Phase 2: Inventory & Warehouse
            CREATE TABLE IF NOT EXISTS stock_locations (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, parent_id TEXT, name TEXT NOT NULL,
                usage TEXT NOT NULL, barcode TEXT, removal_strategy TEXT NOT NULL DEFAULT 'Fifo'
            );
            CREATE TABLE IF NOT EXISTS warehouses (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, code TEXT NOT NULL, name TEXT NOT NULL,
                reception_steps INTEGER NOT NULL DEFAULT 1, delivery_steps INTEGER NOT NULL DEFAULT 1,
                lot_stock_location_id TEXT NOT NULL, input_location_id TEXT, output_location_id TEXT
            );
            CREATE TABLE IF NOT EXISTS stock_routes (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL, rules_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS putaway_rules (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, product_or_category TEXT NOT NULL,
                in_location_id TEXT NOT NULL, out_location_id TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS stock_pickings (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                picking_type TEXT NOT NULL, state TEXT NOT NULL, partner_id TEXT,
                origin_doc TEXT, scheduled_date TEXT NOT NULL, backorder_of_id TEXT
            );
            CREATE TABLE IF NOT EXISTS stock_moves (
                id TEXT PRIMARY KEY, picking_id TEXT NOT NULL, product_id TEXT NOT NULL,
                src_location_id TEXT NOT NULL, dest_location_id TEXT NOT NULL,
                demand_qty TEXT NOT NULL, done_qty TEXT NOT NULL DEFAULT '0',
                uom TEXT NOT NULL, lot_serial_id TEXT, package_id TEXT, unit_cost TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS stock_lots_serials (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, product_id TEXT NOT NULL,
                tracking_type TEXT NOT NULL, code TEXT NOT NULL, mfg_date TEXT,
                best_before TEXT, removal_date TEXT, alert_date TEXT, expiry_date TEXT,
                UNIQUE(company_id, product_id, code)
            );
            CREATE TABLE IF NOT EXISTS stock_valuation_layers (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, product_id TEXT NOT NULL,
                move_id TEXT NOT NULL, qty TEXT NOT NULL, remaining_qty TEXT NOT NULL,
                unit_cost TEXT NOT NULL, total_value TEXT NOT NULL, created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS landed_costs (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL, date TEXT NOT NULL,
                picking_ids_json TEXT NOT NULL, cost_lines_json TEXT NOT NULL,
                split_method TEXT NOT NULL, state TEXT NOT NULL, posted_voucher_id TEXT
            );
            CREATE TABLE IF NOT EXISTS reordering_rules (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, product_id TEXT NOT NULL,
                location_id TEXT NOT NULL, min_qty TEXT NOT NULL, max_qty TEXT NOT NULL,
                qty_multiple TEXT NOT NULL DEFAULT '1', lead_days INTEGER NOT NULL DEFAULT 0,
                temporary INTEGER NOT NULL DEFAULT 0
            );

            -- Phase 3: Procurement
            CREATE TABLE IF NOT EXISTS vendor_pricelists (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, vendor_id TEXT NOT NULL,
                product_id TEXT NOT NULL, vendor_sku TEXT, min_qty TEXT NOT NULL DEFAULT '1',
                price TEXT NOT NULL, currency TEXT NOT NULL DEFAULT 'INR',
                valid_from TEXT, valid_to TEXT, lead_time_days INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS purchase_orders (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                state TEXT NOT NULL, vendor_id TEXT NOT NULL, order_date TEXT NOT NULL,
                expected_date TEXT, currency TEXT NOT NULL DEFAULT 'INR', agreement_id TEXT,
                dropship_partner_id TEXT, lines_json TEXT NOT NULL, total_amount TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS purchase_agreements (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                kind TEXT NOT NULL, vendor_id TEXT, valid_until TEXT,
                lines_json TEXT NOT NULL, state TEXT NOT NULL
            );

            -- Phase 4: CRM, Sales & POS
            CREATE TABLE IF NOT EXISTS crm_stages (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                seq INTEGER NOT NULL, is_won INTEGER NOT NULL DEFAULT 0, default_prob_pct TEXT NOT NULL DEFAULT '10'
            );
            CREATE TABLE IF NOT EXISTS crm_leads (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, kind TEXT NOT NULL,
                title TEXT NOT NULL, partner_id TEXT, stage_id TEXT NOT NULL,
                team_id TEXT, assignee_id TEXT, expected_revenue TEXT NOT NULL DEFAULT '0',
                probability TEXT NOT NULL DEFAULT '10', source TEXT, lost_reason TEXT,
                score INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS pricelists (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                currency TEXT NOT NULL DEFAULT 'INR', rules_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sales_orders (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                state TEXT NOT NULL, partner_id TEXT NOT NULL, pricelist_id TEXT,
                invoicing_policy TEXT NOT NULL, validity_date TEXT, lines_json TEXT NOT NULL,
                optional_lines_json TEXT NOT NULL DEFAULT '[]', total_amount TEXT NOT NULL,
                margin_amount TEXT NOT NULL DEFAULT '0', portal_token TEXT, signed_by TEXT, signed_at TEXT
            );
            CREATE TABLE IF NOT EXISTS loyalty_programs (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                kind TEXT NOT NULL, rules_json TEXT NOT NULL, rewards_json TEXT NOT NULL,
                active INTEGER NOT NULL DEFAULT 1
            );
            CREATE TABLE IF NOT EXISTS pos_offline_outbox (
                id TEXT PRIMARY KEY, terminal_id TEXT NOT NULL, payload_json TEXT NOT NULL,
                synced INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS pos_restaurant_tables (
                id TEXT PRIMARY KEY, floor_name TEXT NOT NULL, table_code TEXT NOT NULL,
                seats INTEGER NOT NULL, x_pos REAL NOT NULL, y_pos REAL NOT NULL,
                active_order_id TEXT, state TEXT NOT NULL
            );

            -- Phase 5: Manufacturing, Maintenance & Repairs
            CREATE TABLE IF NOT EXISTS boms (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, product_id TEXT NOT NULL,
                bom_type TEXT NOT NULL, qty TEXT NOT NULL DEFAULT '1', extra_unit_cost TEXT NOT NULL DEFAULT '0',
                lines_json TEXT NOT NULL, byproducts_json TEXT NOT NULL DEFAULT '[]',
                operations_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS work_centers (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                cost_per_hour TEXT NOT NULL, capacity INTEGER NOT NULL DEFAULT 1,
                setup_mins INTEGER NOT NULL DEFAULT 0, cleanup_mins INTEGER NOT NULL DEFAULT 0,
                oee_target_pct TEXT NOT NULL DEFAULT '85'
            );
            CREATE TABLE IF NOT EXISTS manufacturing_orders (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                bom_id TEXT NOT NULL, product_id TEXT NOT NULL, qty_to_produce TEXT NOT NULL,
                qty_produced TEXT NOT NULL DEFAULT '0', steps INTEGER NOT NULL DEFAULT 1,
                state TEXT NOT NULL, subcontractor_id TEXT, wip_cost TEXT NOT NULL DEFAULT '0',
                scheduled_start TEXT
            );
            CREATE TABLE IF NOT EXISTS work_orders (
                id TEXT PRIMARY KEY, mo_id TEXT NOT NULL, work_center_id TEXT NOT NULL,
                name TEXT NOT NULL, seq INTEGER NOT NULL, depends_on_id TEXT,
                planned_mins INTEGER NOT NULL, actual_mins INTEGER NOT NULL DEFAULT 0, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS maintenance_equipment (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                serial_no TEXT, work_center_id TEXT, warranty_expiry TEXT, mtbf_days INTEGER
            );
            CREATE TABLE IF NOT EXISTS maintenance_requests (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, equipment_id TEXT NOT NULL,
                kind TEXT NOT NULL, stage TEXT NOT NULL, scheduled_date TEXT,
                completed_at TEXT, assignee_id TEXT
            );
            CREATE TABLE IF NOT EXISTS repair_orders (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                partner_id TEXT NOT NULL, product_id TEXT NOT NULL, lot_serial_id TEXT,
                under_warranty INTEGER NOT NULL DEFAULT 0, parts_json TEXT NOT NULL,
                service_fee TEXT NOT NULL DEFAULT '0', state TEXT NOT NULL, invoice_id TEXT
            );

            -- Phase 6: Human Resources
            CREATE TABLE IF NOT EXISTS hr_departments (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                parent_id TEXT, manager_id TEXT
            );
            CREATE TABLE IF NOT EXISTS hr_applicants (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, job_title TEXT NOT NULL,
                name TEXT NOT NULL, email TEXT, phone TEXT, stage TEXT NOT NULL,
                rating INTEGER NOT NULL DEFAULT 0, expected_salary TEXT, resume_attachment_id TEXT
            );
            CREATE TABLE IF NOT EXISTS hr_leave_types (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                paid INTEGER NOT NULL DEFAULT 1, requires_approval INTEGER NOT NULL DEFAULT 1,
                accrual_per_month TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS hr_leave_requests (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, employee_id TEXT NOT NULL,
                leave_type_id TEXT NOT NULL, date_from TEXT NOT NULL, date_to TEXT NOT NULL,
                days TEXT NOT NULL, state TEXT NOT NULL, approver_id TEXT
            );
            CREATE TABLE IF NOT EXISTS hr_attendance_punches (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, employee_id TEXT NOT NULL,
                check_in TEXT NOT NULL, check_out TEXT, mode TEXT NOT NULL,
                geo_lat_lon TEXT, worked_hours TEXT NOT NULL DEFAULT '0', overtime_hours TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS hr_expense_claims (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, employee_id TEXT NOT NULL,
                date TEXT NOT NULL, description TEXT NOT NULL, amount TEXT NOT NULL,
                tax_rate TEXT NOT NULL DEFAULT '0', analytic_dist_json TEXT NOT NULL DEFAULT '[]',
                receipt_attachment_id TEXT, state TEXT NOT NULL, posted_voucher_id TEXT
            );
            CREATE TABLE IF NOT EXISTS fleet_contracts (
                id TEXT PRIMARY KEY, vehicle_id TEXT NOT NULL, kind TEXT NOT NULL,
                vendor_id TEXT, start_date TEXT NOT NULL, end_date TEXT NOT NULL, recurring_cost TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS fleet_odometer_logs (
                id TEXT PRIMARY KEY, vehicle_id TEXT NOT NULL, date TEXT NOT NULL, reading_km TEXT NOT NULL
            );

            -- Phase 7: Projects, Timesheets & Helpdesk
            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                partner_id TEXT, analytic_account_id TEXT, budget_amount TEXT NOT NULL DEFAULT '0',
                stages_json TEXT NOT NULL, milestones_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS project_tasks (
                id TEXT PRIMARY KEY, project_id TEXT NOT NULL, parent_task_id TEXT,
                title TEXT NOT NULL, stage TEXT NOT NULL, assignee_ids_json TEXT NOT NULL DEFAULT '[]',
                deadline TEXT, priority INTEGER NOT NULL DEFAULT 1,
                planned_hours TEXT NOT NULL DEFAULT '0', blocked_by_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS timesheet_entries (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, employee_id TEXT NOT NULL,
                project_id TEXT NOT NULL, task_id TEXT, work_date TEXT NOT NULL,
                hours TEXT NOT NULL, hourly_cost TEXT NOT NULL, billable INTEGER NOT NULL DEFAULT 1,
                billed_so_line_id TEXT, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS calendar_events (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, title TEXT NOT NULL,
                start_at TEXT NOT NULL, end_at TEXT NOT NULL, rrule TEXT, attendees_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE IF NOT EXISTS helpdesk_tickets (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, number TEXT NOT NULL,
                partner_id TEXT, subject TEXT NOT NULL, stage TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 1, sla_deadline TEXT, assignee_id TEXT, rating INTEGER
            );

            -- Phase 8: Email & SMS Marketing
            CREATE TABLE IF NOT EXISTS mailing_lists (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                is_dynamic INTEGER NOT NULL DEFAULT 0, segment_filter_json TEXT
            );
            CREATE TABLE IF NOT EXISTS mailing_contacts (
                id TEXT PRIMARY KEY, list_id TEXT NOT NULL, partner_id TEXT,
                email TEXT, phone TEXT, opt_in_at TEXT, bounced INTEGER NOT NULL DEFAULT 0,
                unsubscribed INTEGER NOT NULL DEFAULT 0, dnd_blocked INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS email_campaigns (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                subject TEXT NOT NULL, preview_text TEXT, template_html TEXT NOT NULL,
                template_text TEXT NOT NULL, ab_variant_b_json TEXT, utm_source TEXT,
                utm_medium TEXT, utm_campaign TEXT, list_id TEXT NOT NULL,
                scheduled_at TEXT, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sms_campaigns (
                id TEXT PRIMARY KEY, company_id TEXT NOT NULL, name TEXT NOT NULL,
                body_tpl TEXT NOT NULL, dlt_template_id TEXT, dlt_entity_id TEXT,
                sender_id TEXT, list_id TEXT NOT NULL, scheduled_at TEXT, state TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS campaign_deliveries (
                id TEXT PRIMARY KEY, campaign_id TEXT NOT NULL, channel TEXT NOT NULL,
                contact_id TEXT NOT NULL, recipient TEXT NOT NULL, provider_msg_id TEXT,
                status TEXT NOT NULL, updated_at TEXT NOT NULL
            );
            PRAGMA user_version = 10;
            ",
        )
        .map_err(|e| format!("SQLite migration v10 error: {}", e))?;
    }
    if ver < 10 {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS stock_instances_index (
                company_id TEXT NOT NULL,
                instance_id TEXT NOT NULL,
                part_id TEXT NOT NULL,
                location_id TEXT NOT NULL,
                serial TEXT NOT NULL,
                batch TEXT NOT NULL,
                status INTEGER NOT NULL,
                quantity REAL NOT NULL,
                expiry_date TEXT NOT NULL,
                PRIMARY KEY (company_id, instance_id)
            );
            CREATE TABLE IF NOT EXISTS stock_history_log (
                id TEXT PRIMARY KEY,
                company_id TEXT NOT NULL,
                instance_id TEXT NOT NULL,
                code INTEGER NOT NULL,
                delta_qty REAL NOT NULL,
                new_qty REAL NOT NULL,
                notes TEXT NOT NULL,
                user TEXT NOT NULL,
                timestamp_utc TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS build_orders_index (
                company_id TEXT NOT NULL,
                build_id TEXT NOT NULL,
                reference TEXT NOT NULL,
                part_id TEXT NOT NULL,
                status INTEGER NOT NULL,
                quantity REAL NOT NULL,
                completed REAL NOT NULL,
                PRIMARY KEY (company_id, build_id)
            );
            CREATE TABLE IF NOT EXISTS work_packages_index (
                company_id TEXT NOT NULL,
                wp_id TEXT NOT NULL,
                project_id TEXT NOT NULL,
                subject TEXT NOT NULL,
                wp_type TEXT NOT NULL,
                status TEXT NOT NULL,
                start_date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                done_ratio REAL NOT NULL,
                PRIMARY KEY (company_id, wp_id)
            );
            CREATE TABLE IF NOT EXISTS time_entries_index (
                company_id TEXT NOT NULL,
                entry_id TEXT NOT NULL,
                project_id TEXT NOT NULL,
                wp_id TEXT NOT NULL,
                employee_id TEXT NOT NULL,
                spent_on TEXT NOT NULL,
                hours REAL NOT NULL,
                effective_cost REAL NOT NULL,
                billable INTEGER NOT NULL,
                billed_voucher_id TEXT NOT NULL,
                PRIMARY KEY (company_id, entry_id)
            );
            CREATE INDEX IF NOT EXISTS idx_vouchers_index_comp_date ON vouchers_index(company_id, date);
            CREATE INDEX IF NOT EXISTS idx_ledgers_index_comp_group ON ledgers_index(company_id, group_name);
            CREATE INDEX IF NOT EXISTS idx_stock_inst_comp_part ON stock_instances_index(company_id, part_id);
            CREATE INDEX IF NOT EXISTS idx_wp_comp_proj ON work_packages_index(company_id, project_id);
            ",
        )
        .map_err(|e| format!("SQLite tcinventory index table init error: {}", e))?;
        const V11_PARITY_SQL: &str =
            include_str!("../crates/tcraft-acct-parity/migrations/v11_erp_parity.sql");
        conn.execute_batch(V11_PARITY_SQL)
            .map_err(|e| format!("SQLite v11 parity migration error: {}", e))?;
    }
    Ok(conn)
}

/// Atomically increments a document sequence in SQLite (`UPDATE ... RETURNING`) and returns the allocated number.
#[allow(dead_code)]
pub fn atomic_next_sequence(db_path: &Path, company_id: &str, code: &str) -> Result<u64, String> {
    let conn = open_and_init(db_path)?;
    let num: i64 = conn
        .query_row(
            "UPDATE document_sequences SET next_number = next_number + 1 WHERE company_id = ?1 AND code = ?2 RETURNING next_number - 1",
            params![company_id, code],
            |r| r.get(0),
        )
        .map_err(|e| format!("Sequence '{}' not found or failed: {}", code, e))?;
    Ok(num.max(1) as u64)
}

pub fn save_workspace_to_sqlite(db_path: &Path, ws: &WorkspaceData) -> Result<(), String> {
    let mut conn = open_and_init(db_path)?;
    let tx = conn
        .transaction()
        .map_err(|e| format!("SQLite transaction error: {}", e))?;

    let group_companies_json =
        serde_json::to_string(&ws.group_companies).map_err(|e| e.to_string())?;
    let shortcuts_json = serde_json::to_string(&ws.shortcuts).map_err(|e| e.to_string())?;
    let theme_json = serde_json::to_string(&ws.theme).map_err(|e| e.to_string())?;
    let setup_mode_json = serde_json::to_string(&ws.setup_mode).map_err(|e| e.to_string())?;
    let auth_users_json = serde_json::to_string(&ws.auth_users).map_err(|e| e.to_string())?;
    let cloud_connectors_json =
        serde_json::to_string(&ws.cloud_connectors).map_err(|e| e.to_string())?;
    let remote_dbs_json = serde_json::to_string(&ws.remote_dbs).map_err(|e| e.to_string())?;
    let pos_shifts_json = serde_json::to_string(&ws.pos_shifts).map_err(|e| e.to_string())?;
    let pos_held_bills_json =
        serde_json::to_string(&ws.pos_held_bills).map_err(|e| e.to_string())?;
    let remote_grants_json =
        serde_json::to_string(&ws.remote_grants).map_err(|e| e.to_string())?;
    let whatsapp_json = serde_json::to_string(&ws.whatsapp).map_err(|e| e.to_string())?;
    let lan_bind_str = if ws.lan_bind_all_interfaces { "1" } else { "0" };
    let rev_str = ws.workspace_revision.to_string();
    let saved_views_json =
        serde_json::to_string(&ws.saved_views).map_err(|e| e.to_string())?;
    let voucher_more_details_json =
        serde_json::to_string(&ws.voucher_more_details).map_err(|e| e.to_string())?;
    let notifications_json =
        serde_json::to_string(&ws.notifications).map_err(|e| e.to_string())?;
    let backup_schedules_json =
        serde_json::to_string(&ws.backup_schedules).map_err(|e| e.to_string())?;
    let backup_history_json =
        serde_json::to_string(&ws.backup_history).map_err(|e| e.to_string())?;

    let meta_pairs = [
        ("active_company_id", ws.active_company_id.as_str()),
        ("default_export_dir", ws.default_export_dir.as_str()),
        ("group_companies_json", group_companies_json.as_str()),
        ("shortcuts_json", shortcuts_json.as_str()),
        ("theme_json", theme_json.as_str()),
        ("setup_mode_json", setup_mode_json.as_str()),
        ("auth_users_json", auth_users_json.as_str()),
        ("cloud_connectors_json", cloud_connectors_json.as_str()),
        ("remote_dbs_json", remote_dbs_json.as_str()),
        ("pos_shifts_json", pos_shifts_json.as_str()),
        ("pos_held_bills_json", pos_held_bills_json.as_str()),
        ("remote_grants_json", remote_grants_json.as_str()),
        ("whatsapp_json", whatsapp_json.as_str()),
        ("lan_bind_all_interfaces", lan_bind_str),
        ("lan_peer_url", ws.lan_peer_url.as_str()),
        ("workspace_revision", rev_str.as_str()),
        ("saved_views_json", saved_views_json.as_str()),
        ("voucher_more_details_json", voucher_more_details_json.as_str()),
        ("notifications_json", notifications_json.as_str()),
        ("backup_schedules_json", backup_schedules_json.as_str()),
        ("backup_history_json", backup_history_json.as_str()),
    ];
    for (k, v) in meta_pairs {
        tx.execute(
            "INSERT INTO workspace_meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![k, v],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM companies", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM ledgers_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM vouchers_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM stock_instances_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM stock_history_log", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM build_orders_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM work_packages_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM time_entries_index", [])
        .map_err(|e| e.to_string())?;

    let now = chrono::Utc::now().to_rfc3339();
    for c in &ws.companies {
        let c_json = serde_json::to_string(c).map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO companies (id, name, state, state_code, gstin, updated_at, data_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                c.id,
                c.name,
                c.state,
                c.state_code,
                c.features.gstin,
                now,
                c_json
            ],
        )
        .map_err(|e| e.to_string())?;

        for l in &c.ledgers {
            let l_json = serde_json::to_string(l).map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT OR REPLACE INTO ledgers_index (company_id, ledger_id, name, group_name, data_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![c.id, l.id, l.name, l.group, l_json],
            )
            .map_err(|e| e.to_string())?;
        }

        for v in &c.vouchers {
            let v_json = serde_json::to_string(v).map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT OR REPLACE INTO vouchers_index (company_id, voucher_id, voucher_number, date, voucher_type, grand_total, data_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    c.id,
                    v.id,
                    v.voucher_number,
                    v.date,
                    v.voucher_type.label(),
                    crate::models::dec_to_f64(v.grand_total),
                    v_json
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        for si in &c.tcinventory.stock_instances {
            tx.execute(
                "INSERT OR REPLACE INTO stock_instances_index (company_id, instance_id, part_id, location_id, serial, batch, status, quantity, expiry_date)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    c.id,
                    si.id,
                    si.part_id,
                    si.location_id,
                    si.serial.as_deref().unwrap_or(""),
                    si.batch,
                    si.status.code(),
                    crate::models::dec_to_f64(si.quantity),
                    si.expiry_date.as_deref().unwrap_or("")
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        for h in &c.tcinventory.stock_history {
            tx.execute(
                "INSERT OR REPLACE INTO stock_history_log (id, company_id, instance_id, code, delta_qty, new_qty, notes, user, timestamp_utc)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    h.id,
                    c.id,
                    h.instance_id,
                    h.code.code(),
                    crate::models::dec_to_f64(h.delta_qty),
                    crate::models::dec_to_f64(h.new_qty),
                    h.notes,
                    h.user,
                    h.timestamp_utc
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        for bo in &c.tcinventory.build_orders {
            tx.execute(
                "INSERT OR REPLACE INTO build_orders_index (company_id, build_id, reference, part_id, status, quantity, completed)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    c.id,
                    bo.id,
                    bo.reference,
                    bo.part_id,
                    bo.status.code(),
                    crate::models::dec_to_f64(bo.quantity),
                    crate::models::dec_to_f64(bo.completed)
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        for wp in &c.tcproject.work_packages {
            tx.execute(
                "INSERT OR REPLACE INTO work_packages_index (company_id, wp_id, project_id, subject, wp_type, status, start_date, due_date, done_ratio)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    c.id,
                    wp.id,
                    wp.project_id,
                    wp.subject,
                    wp.wp_type.label(),
                    wp.status.label(),
                    wp.start_date.as_deref().unwrap_or(""),
                    wp.due_date.as_deref().unwrap_or(""),
                    crate::models::dec_to_f64(wp.effective_done_ratio())
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        for te in &c.tcproject.time_entries {
            tx.execute(
                "INSERT OR REPLACE INTO time_entries_index (company_id, entry_id, project_id, wp_id, employee_id, spent_on, hours, effective_cost, billable, billed_voucher_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    c.id,
                    te.id,
                    te.project_id,
                    te.wp_id,
                    te.employee_id,
                    te.spent_on,
                    crate::models::dec_to_f64(te.hours),
                    crate::models::dec_to_f64(te.effective_cost()),
                    if te.billable { 1i32 } else { 0i32 },
                    te.billed_voucher_id.as_deref().unwrap_or("")
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| format!("SQLite commit error: {}", e))?;
    Ok(())
}

pub fn load_workspace_from_sqlite(db_path: &Path) -> Result<Option<WorkspaceData>, String> {
    if !db_path.exists() {
        return Ok(None);
    }
    let conn = open_and_init(db_path)?;

    let mut stmt = conn
        .prepare("SELECT data_json FROM companies ORDER BY rowid ASC")
        .map_err(|e| e.to_string())?;
    let company_jsons = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;

    let mut companies = Vec::new();
    for item in company_jsons {
        let json_str = item.map_err(|e| e.to_string())?;
        let comp: Company = serde_json::from_str(&json_str)
            .map_err(|e| format!("Corrupt company JSON in SQLite: {}", e))?;
        companies.push(comp);
    }

    if companies.is_empty() {
        return Ok(None);
    }

    let get_meta = |k: &str| -> Option<String> {
        conn.query_row(
            "SELECT value FROM workspace_meta WHERE key = ?1",
            params![k],
            |row| row.get::<_, String>(0),
        )
        .ok()
    };

    let active_company_id = get_meta("active_company_id")
        .filter(|id| companies.iter().any(|c| &c.id == id))
        .unwrap_or_else(|| companies[0].id.clone());
    let default_export_dir = get_meta("default_export_dir").unwrap_or_default();
    let group_companies: Vec<GroupCompany> = get_meta("group_companies_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let shortcuts: Vec<ShortcutBinding> = get_meta("shortcuts_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(crate::models::default_shortcuts);
    let theme: crate::theme_engine::ThemeConfig = get_meta("theme_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let setup_mode: crate::auth::SetupMode = get_meta("setup_mode_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(crate::auth::SetupMode::Normal);
    let auth_users: Vec<crate::auth::AuthUser> = get_meta("auth_users_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let cloud_connectors: Vec<crate::cloud_sync::CloudConnectorConfig> =
        get_meta("cloud_connectors_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(crate::cloud_sync::default_cloud_connectors);
    let remote_dbs: Vec<crate::cloud_sync::RemoteDbConfig> = get_meta("remote_dbs_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let pos_shifts: Vec<crate::pos::PosShiftSession> = get_meta("pos_shifts_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let pos_held_bills: Vec<crate::pos::PosHeldBill> = get_meta("pos_held_bills_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let remote_grants: Vec<crate::models::RemoteAccessGrant> = get_meta("remote_grants_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let whatsapp: crate::models::WhatsAppConfig = get_meta("whatsapp_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let lan_bind_all_interfaces = get_meta("lan_bind_all_interfaces").as_deref() == Some("1");
    let lan_peer_url = get_meta("lan_peer_url").unwrap_or_default();
    let workspace_revision = get_meta("workspace_revision")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(1);
    let saved_views: Vec<crate::models::SavedReportView> = get_meta("saved_views_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let voucher_more_details: std::collections::HashMap<String, crate::models::VoucherMoreDetails> =
        get_meta("voucher_more_details_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
    let notifications: Vec<tcraft_acct_parity::AppNotification> =
        get_meta("notifications_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
    let backup_schedules: Vec<tcraft_acct_parity::BackupScheduleSpec> =
        get_meta("backup_schedules_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
    let backup_history: Vec<tcraft_acct_parity::BackupRecordEntry> =
        get_meta("backup_history_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

    Ok(Some(WorkspaceData {
        companies,
        active_company_id,
        group_companies,
        shortcuts,
        default_export_dir,
        theme,
        setup_mode,
        auth_users,
        cloud_connectors,
        remote_dbs,
        pos_shifts,
        pos_held_bills,
        remote_grants,
        whatsapp,
        lan_bind_all_interfaces,
        lan_peer_url,
        workspace_revision,
        saved_views,
        voucher_more_details,
        notifications,
        backup_schedules,
        backup_history,
    }))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseJsonDump {
    pub exported_at_utc: String,
    pub database_path: String,
    pub workspace: WorkspaceData,
    pub tables: DatabaseTablesJson,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseTablesJson {
    pub workspace_meta: Vec<Value>,
    pub companies: Vec<Value>,
    pub ledgers_index: Vec<Value>,
    pub vouchers_index: Vec<Value>,
}

/// Exports the entire SQLite database (all tables & JSON records) into a single `.json` file.
pub fn export_database_as_json(db_path: &Path, out_path: &Path) -> Result<(), String> {
    let mut ws = load_workspace_from_sqlite(db_path)?
        .ok_or_else(|| "SQLite database has no companies to export".to_string())?;
    let conn = open_and_init(db_path)?;

    let mut meta_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT key, value FROM workspace_meta ORDER BY key")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (k, v) = r.map_err(|e| e.to_string())?;
            let parsed_val = serde_json::from_str::<Value>(&v).unwrap_or(Value::String(v));
            meta_rows.push(serde_json::json!({ "key": k, "value": parsed_val }));
        }
    }

    let mut company_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT id, name, state, state_code, gstin, updated_at, data_json FROM companies ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (id, name, state, state_code, gstin, updated_at, data_json) =
                r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&data_json).unwrap_or(Value::Null);
            company_rows.push(serde_json::json!({
                "id": id,
                "name": name,
                "state": state,
                "state_code": state_code,
                "gstin": gstin,
                "updated_at": updated_at,
                "data": data,
            }));
        }
    }

    let mut ledger_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT company_id, ledger_id, name, group_name, data_json FROM ledgers_index ORDER BY company_id, name")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (cid, lid, name, grp, dj) = r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&dj).unwrap_or(Value::Null);
            ledger_rows.push(serde_json::json!({
                "company_id": cid,
                "ledger_id": lid,
                "name": name,
                "group_name": grp,
                "data": data,
            }));
        }
    }

    let mut voucher_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT company_id, voucher_id, voucher_number, date, voucher_type, grand_total, data_json FROM vouchers_index ORDER BY date, voucher_number")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (cid, vid, vno, date, vt, total, dj) = r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&dj).unwrap_or(Value::Null);
            voucher_rows.push(serde_json::json!({
                "company_id": cid,
                "voucher_id": vid,
                "voucher_number": vno,
                "date": date,
                "voucher_type": vt,
                "grand_total": total,
                "data": data,
            }));
        }
    }

    for u in &mut ws.auth_users {
        u.password_hash = "[REDACTED]".into();
        u.salt = "[REDACTED]".into();
    }
    for g in &mut ws.remote_grants {
        g.token = "[REDACTED]".into();
    }
    for db in &mut ws.remote_dbs {
        if !db.auth_token_or_password.is_empty() {
            db.auth_token_or_password = "[REDACTED]".into();
        }
    }
    for cc in &mut ws.cloud_connectors {
        if !cc.access_token.is_empty() {
            cc.access_token = "[REDACTED]".into();
        }
    }
    if !ws.whatsapp.cloud_api_token.is_empty() {
        ws.whatsapp.cloud_api_token = "[REDACTED]".into();
    }
    for c in &mut ws.companies {
        if !c.portals.gst_gsp_client_secret.is_empty() {
            c.portals.gst_gsp_client_secret = "[REDACTED]".into();
        }
        if !c.portals.webhook_secret.is_empty() {
            c.portals.webhook_secret = "[REDACTED]".into();
        }
    }
    for row in &mut meta_rows {
        let is_secret = row
            .get("key")
            .and_then(|v| v.as_str())
            .is_some_and(|k| {
                matches!(
                    k,
                    "auth_users_json"
                        | "remote_grants_json"
                        | "remote_dbs_json"
                        | "cloud_connectors_json"
                        | "whatsapp_json"
                )
            });
        if is_secret {
            row["value"] = serde_json::json!("[REDACTED]");
        }
    }

    let dump = DatabaseJsonDump {
        exported_at_utc: chrono::Utc::now().to_rfc3339(),
        database_path: db_path.display().to_string(),
        workspace: ws,
        tables: DatabaseTablesJson {
            workspace_meta: meta_rows,
            companies: company_rows,
            ledgers_index: ledger_rows,
            vouchers_index: voucher_rows,
        },
    };

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let pretty = serde_json::to_string_pretty(&dump).map_err(|e| e.to_string())?;
    fs::write(out_path, pretty).map_err(|e| e.to_string())?;
    Ok(())
}

/// Imports/restores a full `WorkspaceData` from an exported database JSON file.
pub fn import_database_from_json(json_path: &Path) -> Result<WorkspaceData, String> {
    let meta = fs::metadata(json_path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > 100 * 1024 * 1024 {
        return Err("JSON import file must be a regular file under 100 MB".into());
    }
    let text = fs::read_to_string(json_path).map_err(|e| e.to_string())?;
    if let Ok(dump) = serde_json::from_str::<DatabaseJsonDump>(&text) {
        if !dump.workspace.companies.is_empty() {
            return Ok(dump.workspace);
        }
    }
    if let Ok(ws) = serde_json::from_str::<WorkspaceData>(&text) {
        if !ws.companies.is_empty() {
            return Ok(ws);
        }
    }
    Err("File is not a valid TCraft SQLite JSON export or WorkspaceData JSON".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkedMigrationState {
    pub migration_name: String,
    pub last_migrated_rowid: i64,
    pub processed_rows: usize,
    pub total_rows: usize,
    pub status: String, // "Idle" | "Paused" | "Completed"
    pub updated_at: String,
}

pub fn get_migration_state(db_path: &Path, migration_name: &str) -> Result<ChunkedMigrationState, String> {
    let conn = open_and_init(db_path)?;
    let total_rows: usize = conn
        .query_row("SELECT COUNT(*) FROM vouchers_index", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0) as usize;
    let existing = conn.query_row(
        "SELECT last_migrated_rowid, processed_rows, status, updated_at FROM migration_state WHERE migration_name = ?1",
        params![migration_name],
        |r| {
            Ok(ChunkedMigrationState {
                migration_name: migration_name.to_string(),
                last_migrated_rowid: r.get(0)?,
                processed_rows: r.get::<_, i64>(1)? as usize,
                total_rows,
                status: r.get(2)?,
                updated_at: r.get(3)?,
            })
        },
    );
    Ok(existing.unwrap_or(ChunkedMigrationState {
        migration_name: migration_name.to_string(),
        last_migrated_rowid: 0,
        processed_rows: 0,
        total_rows,
        status: "Idle".into(),
        updated_at: String::new(),
    }))
}

/// Runs a single pausable chunk of background schema/data migration using `last_migrated_rowid`.
pub fn run_chunked_migration_step(
    db_path: &Path,
    migration_name: &str,
    chunk_size: usize,
) -> Result<ChunkedMigrationState, String> {
    let conn = open_and_init(db_path)?;
    let state = get_migration_state(db_path, migration_name)?;
    let mut stmt = conn
        .prepare("SELECT rowid, company_id, voucher_id, data_json FROM vouchers_index WHERE rowid > ?1 ORDER BY rowid ASC LIMIT ?2")
        .map_err(|e| e.to_string())?;
    let limit_i64 = i64::try_from(chunk_size.max(1)).unwrap_or(1000);
    let rows = stmt
        .query_map(params![state.last_migrated_rowid, limit_i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut last_rowid = state.last_migrated_rowid;
    let mut count = 0usize;
    for row in rows {
        let (rowid, cid, vid, data_json) = row.map_err(|e| e.to_string())?;
        // Validate & normalize JSON payload during migration chunk
        if let Ok(v) = serde_json::from_str::<crate::models::Voucher>(&data_json) {
            let normalized = serde_json::to_string(&v).map_err(|e| e.to_string())?;
            conn.execute(
                "UPDATE vouchers_index SET data_json = ?1 WHERE company_id = ?2 AND voucher_id = ?3",
                params![normalized, cid, vid],
            )
            .map_err(|e| e.to_string())?;
        }
        last_rowid = rowid;
        count += 1;
    }

    let processed = (state.processed_rows + count).min(state.total_rows);
    let status = if count < chunk_size || processed >= state.total_rows {
        "Completed".to_string()
    } else {
        "Paused".to_string()
    };
    let now = chrono::Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO migration_state (migration_name, last_migrated_rowid, processed_rows, total_rows, status, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(migration_name) DO UPDATE SET
            last_migrated_rowid = excluded.last_migrated_rowid,
            processed_rows = excluded.processed_rows,
            total_rows = excluded.total_rows,
            status = excluded.status,
            updated_at = excluded.updated_at",
        params![migration_name, last_rowid, processed as i64, state.total_rows as i64, status, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(ChunkedMigrationState {
        migration_name: migration_name.to_string(),
        last_migrated_rowid: last_rowid,
        processed_rows: processed,
        total_rows: state.total_rows,
        status,
        updated_at: now,
    })
}

const DB_ENC_MAGIC: &[u8; 9] = b"TCRAFTDB1";

/// Debounced background SQLite persistence worker with synchronous `flush()` on exit.
pub struct PersistenceWorker {
    tx: std::sync::mpsc::Sender<PersistMsg>,
    handle: Option<std::thread::JoinHandle<()>>,
}

enum PersistMsg {
    Save(Box<WorkspaceData>),
    Flush(std::sync::mpsc::Sender<()>),
    Shutdown,
}

impl PersistenceWorker {
    pub fn spawn() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<PersistMsg>();
        let handle = std::thread::Builder::new()
            .name("tcraft-persist".into())
            .spawn(move || {
                let mut pending: Option<Box<WorkspaceData>> = None;
                let debounce = std::time::Duration::from_millis(150);

                loop {
                    let msg = if pending.is_some() {
                        match rx.recv_timeout(debounce) {
                            Ok(m) => Some(m),
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                                if let Some(ws) = pending.take() {
                                    let _ = crate::sample_data::save_workspace(&ws);
                                }
                                None
                            }
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                        }
                    } else {
                        match rx.recv() {
                            Ok(m) => Some(m),
                            Err(_) => break,
                        }
                    };

                    if let Some(m) = msg {
                        match m {
                            PersistMsg::Save(ws) => pending = Some(ws),
                            PersistMsg::Flush(ack) => {
                                if let Some(ws) = pending.take() {
                                    let _ = crate::sample_data::save_workspace(&ws);
                                }
                                let _ = ack.send(());
                            }
                            PersistMsg::Shutdown => {
                                if let Some(ws) = pending.take() {
                                    let _ = crate::sample_data::save_workspace(&ws);
                                }
                                break;
                            }
                        }
                    }
                }
            })
            .expect("failed to spawn persistence worker");

        Self {
            tx,
            handle: Some(handle),
        }
    }

    pub fn enqueue(&self, ws: WorkspaceData) {
        let _ = self.tx.send(PersistMsg::Save(Box::new(ws)));
    }

    pub fn flush(&self) {
        let (ack_tx, ack_rx) = std::sync::mpsc::channel();
        if self.tx.send(PersistMsg::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(std::time::Duration::from_secs(10));
        }
    }
}

impl Drop for PersistenceWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(PersistMsg::Shutdown);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// Encrypts raw SQLite DB bytes at rest using AES-256-GCM (key derived via SHA-256).
pub fn encrypt_db_bytes(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    use aes_gcm::{
        aead::{Aead, KeyInit},
        Aes256Gcm, Nonce,
    };
    use sha2::{Digest, Sha256};

    if passphrase.trim().is_empty() {
        return Err("Passphrase cannot be empty for DB encryption.".to_string());
    }
    let key_hash = Sha256::digest(passphrase.as_bytes());
    let cipher = Aes256Gcm::new_from_slice(&key_hash)
        .map_err(|e| format!("AES-256-GCM init error: {e}"))?;
    // Derive unique 12-byte nonce from timestamp + plaintext hash (no external rand crate needed)
    let mut nonce_hasher = Sha256::new();
    nonce_hasher.update(chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0).to_le_bytes());
    nonce_hasher.update(plaintext);
    let nonce_bytes = &nonce_hasher.finalize()[..12];
    let nonce = Nonce::from_slice(nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| format!("DB encryption failed: {e}"))?;
    let mut out = Vec::with_capacity(DB_ENC_MAGIC.len() + 12 + ciphertext.len());
    out.extend_from_slice(DB_ENC_MAGIC);
    out.extend_from_slice(nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypts AES-256-GCM encrypted SQLite DB bytes and verifies authentication tag.
#[allow(dead_code)]
pub fn decrypt_db_bytes(blob: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    use aes_gcm::{
        aead::{Aead, KeyInit},
        Aes256Gcm, Nonce,
    };
    use sha2::{Digest, Sha256};

    let min_len = DB_ENC_MAGIC.len() + 12;
    if blob.len() < min_len || &blob[..DB_ENC_MAGIC.len()] != DB_ENC_MAGIC {
        return Err("Invalid or unencrypted TCraft DB archive header.".to_string());
    }
    let key_hash = Sha256::digest(passphrase.as_bytes());
    let cipher = Aes256Gcm::new_from_slice(&key_hash)
        .map_err(|e| format!("AES-256-GCM init error: {e}"))?;
    let nonce = Nonce::from_slice(&blob[DB_ENC_MAGIC.len()..min_len]);
    cipher
        .decrypt(nonce, &blob[min_len..])
        .map_err(|_| "DB decryption failed (wrong passphrase or tampered ciphertext).".to_string())
}

/// Reads `src_db` and writes an AES-256-GCM encrypted at-rest archive to `dst_enc`.
pub fn encrypt_sqlite_db_at_rest(src_db: &Path, dst_enc: &Path, passphrase: &str) -> Result<usize, String> {
    let raw = fs::read(src_db).map_err(|e| format!("Failed to read SQLite DB: {e}"))?;
    let enc = encrypt_db_bytes(&raw, passphrase)?;
    fs::write(dst_enc, &enc).map_err(|e| format!("Failed to write encrypted DB: {e}"))?;
    Ok(enc.len())
}

#[cfg(test)]
mod db_encryption_tests {
    use super::*;

    #[test]
    fn test_db_at_rest_aes256_gcm_roundtrip_and_tamper() {
        let sample = b"SQLite format 3\0mock-ledger-data-12345";
        let enc = encrypt_db_bytes(sample, "super-secret-pass").expect("encrypt");
        assert!(enc.starts_with(DB_ENC_MAGIC));
        let dec = decrypt_db_bytes(&enc, "super-secret-pass").expect("decrypt");
        assert_eq!(dec, sample);
        assert!(decrypt_db_bytes(&enc, "wrong-pass").is_err());
        let mut tampered = enc.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xFF;
        assert!(decrypt_db_bytes(&tampered, "super-secret-pass").is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_sqlite_roundtrip_and_json_export() {
        let ws = create_default_workspace();
        let tmp = std::env::temp_dir();
        let db_path = tmp.join("tcraft_test_store.db");
        let json_path = tmp.join("tcraft_test_db_export.json");
        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);

        save_workspace_to_sqlite(&db_path, &ws).unwrap();
        let loaded = load_workspace_from_sqlite(&db_path).unwrap().unwrap();
        assert_eq!(loaded.companies.len(), ws.companies.len());
        assert_eq!(loaded.active_company_id, ws.active_company_id);
        assert_eq!(loaded.companies[0].vouchers.len(), ws.companies[0].vouchers.len());

        export_database_as_json(&db_path, &json_path).unwrap();
        let json_text = fs::read_to_string(&json_path).unwrap();
        assert!(json_text.contains("\"workspace_meta\""));
        assert!(json_text.contains("\"companies\""));
        assert!(json_text.contains("\"ledgers_index\""));
        assert!(json_text.contains("\"vouchers_index\""));

        let imported = import_database_from_json(&json_path).unwrap();
        assert_eq!(imported.companies.len(), ws.companies.len());

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);
    }

    #[test]
    fn test_database_persists_all_written_app_entities() {
        use crate::models::*;

        let mut ws = create_default_workspace();
        let tmp = std::env::temp_dir();
        let db_path = tmp.join("tcraft_test_all_writes.db");
        let json_path = tmp.join("tcraft_test_all_writes.json");
        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);

        // 1. Write workspace-level settings
        ws.default_export_dir = "/tmp/tcraft_exports".into();
        ws.group_companies.push(GroupCompany {
            id: "grp_test".into(),
            name: "Test Group Co".into(),
            member_company_ids: vec!["comp_1".into(), "comp_2".into()],
        });
        ws.shortcuts.push(ShortcutBinding {
            action_id: "test_action".into(),
            label: "Test Action".into(),
            modifier: "Ctrl".into(),
            key: "Y".into(),
        });

        // 2. Write every entity type into active company
        let comp = &mut ws.companies[0];
        comp.groups.push(AccountGroup {
            name: "Cloud Infrastructure".into(),
            parent: "Indirect Expenses".into(),
            nature: GroupNature::Expenses,
            is_gross_profit: false,
        });
        comp.units.push(UnitOfMeasure {
            symbol: "HRS".into(),
            formal_name: "Hours".into(),
            uqc: "HRS-HOURS".into(),
            decimal_places: 2,
        });
        comp.cost_centres.push(CostCentre {
            id: "cc_test".into(),
            name: "R&D Division".into(),
            category: "Department".into(),
        });
        comp.currencies.push(CurrencyMaster {
            symbol: "$".into(),
            formal_name: "USD".into(),
            rate_per_base: crate::models::dec(84.5),
        });
        comp.bank_accounts.push(BankAccount {
            id: "bank_test".into(),
            bank_name: "SBI".into(),
            account_holder: "Test Holder".into(),
            account_number: "9988776655".into(),
            ifsc_code: "SBIN0000123".into(),
            branch: "Main".into(),
            account_type: BankAccountType::Savings,
            upi_id: "test@sbi".into(),
            upi_merchant_name: "Test Merchant".into(),
            is_default: false,
            cheque_printing_enabled: true,
            opening_balance: crate::models::dec(75000.0),
            portal_url: "https://retail.onlinesbi.sbi".into(),
            cheque_books: Vec::new(),
        });
        comp.ledgers.push(Ledger {
            id: "l_test_db".into(),
            name: "SQLite Test Customer".into(),
            group: "Sundry Debtors".into(),
            opening_balance: crate::models::dec(12500.0),
            opening_drcr: DrCr::Dr,
            gstin: "29AABCT9999F1Z5".into(),
            state: "Karnataka".into(),
            state_code: "29".into(),
            pan: "AABCT9999F".into(),
            address: "MG Road".into(),
            phone: "9999999999".into(),
            email: "cust@test.in".into(),
            credit_limit: crate::models::dec(100000.0),
            gst_rate: crate::models::dec(18.0),
            is_bank_ledger: false,
            maintain_bill_by_bill: true,
            default_credit_days: 45,
        });
        comp.stock_items.push(StockItem {
            id: "item_test_db".into(),
            name: "SQLite Widget".into(),
            group: "Hardware".into(),
            category: "Standard".into(),
            unit: "HRS".into(),
            godown: "Main".into(),
            hsn_sac: "998314".into(),
            taxability: Taxability::Taxable,
            gst_rate: crate::models::dec(18.0),
            cess_rate: crate::models::Decimal::ZERO,
            opening_qty: crate::models::dec(5.0),
            opening_rate: crate::models::dec(1000.0),
            standard_selling_price: crate::models::dec(1500.0),
            is_service: true,
            barcode: String::new(),
        });
        comp.employees.push(Employee {
            id: "emp_test_db".into(),
            name: "Ananya Sharma".into(),
            designation: "Lead CA".into(),
            group: "Finance".into(),
            pan: "ABCDE1234F".into(),
            uan: "100998877665".into(),
            esi_number: "ESI12345".into(),
            bank_account: "1122334455".into(),
            ifsc_code: "HDFC0000123".into(),
            monthly_basic: crate::models::dec(80000.0),
            hra: crate::models::dec(32000.0),
            conveyance: crate::models::dec(3000.0),
            pf_applicable: true,
            esi_applicable: false,
            pt_applicable: true,
            tds_monthly: crate::models::dec(5000.0),
        });
        comp.vouchers.push(Voucher {
            id: "v_test_db".into(),
            voucher_type: VoucherType::Sales,
            voucher_number: "DB-INV-001".into(),
            date: "2026-11-29".into(),
            mode: VoucherMode::ItemInvoice,
            party_ledger_id: "l_test_db".into(),
            sales_or_purchase_ledger_id: "l_sales".into(),
            place_of_supply: "Karnataka".into(),
            place_of_supply_code: "29".into(),
            reverse_charge: false,
            is_post_dated: false,
            is_optional: false,
            is_cancelled: false,
            entries: vec![
                VoucherLedgerEntry {
                    ledger_id: "l_test_db".into(),
                    drcr: DrCr::Dr,
                    amount: crate::models::dec(11800.0),
                    cost_centre: "R&D Division".into(),
                },
                VoucherLedgerEntry {
                    ledger_id: "l_sales".into(),
                    drcr: DrCr::Cr,
                    amount: crate::models::dec(11800.0),
                    cost_centre: String::new(),
                },
            ],
            items: vec![VoucherItemLine {
                stock_item_id: "item_test_db".into(),
                description: "SQLite Widget".into(),
                hsn_sac: "998314".into(),
                godown: "Main".into(),
                qty: crate::models::dec(10.0),
                unit: "HRS".into(),
                rate: crate::models::dec(1000.0),
                discount_pct: crate::models::Decimal::ZERO,
                taxable_value: crate::models::dec(10000.0),
                gst_rate: crate::models::dec(18.0),
                cgst: crate::models::dec(900.0),
                sgst: crate::models::dec(900.0),
                igst: crate::models::Decimal::ZERO,
                cess: crate::models::Decimal::ZERO,
                total: crate::models::dec(11800.0),
                actual_qty: None,
                dest_godown: String::new(),
                is_mrp_inclusive: false,
            }],
            total_taxable: crate::models::dec(10000.0),
            total_cgst: crate::models::dec(900.0),
            total_sgst: crate::models::dec(900.0),
            total_igst: crate::models::Decimal::ZERO,
            total_cess: crate::models::Decimal::ZERO,
            grand_total: crate::models::dec(11800.0),
            narration: "Persisted via SQLite".into(),
            irn: "IRN123".into(),
            ack_no: "ACK123".into(),
            ack_date: "2026-11-29".into(),
            eway_bill_no: "EWB999".into(),
            bank_account_id: "bank_test".into(),
            cheque_no: "CHQ777".into(),
            reconciled_date: Some("2026-11-30".into()),
            bank_ref: "NEFT-777".into(),
            bill_allocations: vec![BillAllocation {
                ledger_id: "l_test_db".into(),
                bill_name: "DB-INV-001".into(),
                reference_type: BillReferenceType::NewRef,
                credit_period_days: 45,
                due_date: "2027-01-13".into(),
                amount: crate::models::dec(11800.0),
                drcr: DrCr::Dr,
            }],
            bank_tx_type: crate::models::BankTransactionType::Cheque,
            round_off: crate::models::Decimal::ZERO,
            ..Default::default()
        });
        comp.edit_logs.push(EditLogEntry {
            timestamp: "2026-11-29T12:00:00Z".into(),
            action: "CREATE".into(),
            entity_type: "Voucher".into(),
            entity_id: "v_test_db".into(),
            summary: "Created DB-INV-001".into(),
            user: "admin".into(),
            version: 1,
        before_snapshot: std::collections::BTreeMap::new(),
            after_snapshot: std::collections::BTreeMap::from([("voucher_number".into(), "DB-INV-001".into())]),
        });

        // 3. Save to SQLite, reload from SQLite, export to JSON, and re-import from JSON
        save_workspace_to_sqlite(&db_path, &ws).unwrap();
        let from_db = load_workspace_from_sqlite(&db_path).unwrap().unwrap();
        export_database_as_json(&db_path, &json_path).unwrap();
        let from_json = import_database_from_json(&json_path).unwrap();

        // 4. Verify SQLite index tables and schema version directly via SQL queries
        let conn = Connection::open(&db_path).unwrap();
        let schema_ver: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(schema_ver, 10, "SQLite schema must migrate cleanly to PRAGMA user_version = 10");
        let ledger_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM ledgers_index WHERE company_id = 'comp_1' AND ledger_id = 'l_test_db'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(ledger_count, 1, "SQLite ledgers_index must contain newly written ledger");

        let voucher_total: f64 = conn
            .query_row(
                "SELECT grand_total FROM vouchers_index WHERE company_id = 'comp_1' AND voucher_id = 'v_test_db'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!((voucher_total - 11800.0).abs() < 0.01, "SQLite vouchers_index must contain newly written voucher");

        // 5. Verify every written entity survived both SQLite reload and JSON export/import
        for target in [&from_db, &from_json] {
            assert_eq!(target.default_export_dir, "/tmp/tcraft_exports");
            assert!(target.group_companies.iter().any(|g| g.id == "grp_test"));
            assert!(target.shortcuts.iter().any(|s| s.action_id == "test_action"));

            let c = &target.companies[0];
            assert!(c.groups.iter().any(|g| g.name == "Cloud Infrastructure"));
            assert!(c.units.iter().any(|u| u.symbol == "HRS"));
            assert!(c.cost_centres.iter().any(|cc| cc.id == "cc_test"));
            assert!(c.currencies.iter().any(|cu| cu.formal_name == "USD"));
            assert!(c.bank_accounts.iter().any(|b| b.id == "bank_test"));
            assert!(c.ledgers.iter().any(|l| l.id == "l_test_db" && l.maintain_bill_by_bill && l.default_credit_days == 45));
            assert!(c.stock_items.iter().any(|i| i.id == "item_test_db" && i.is_service));
            assert!(c.employees.iter().any(|e| e.id == "emp_test_db" && (e.monthly_basic - crate::models::dec(80000.0)).abs() < crate::models::dec(0.01)));
            let v = c.vouchers.iter().find(|v| v.id == "v_test_db").expect("Voucher persisted");
            assert_eq!(v.bill_allocations.len(), 1);
            assert_eq!(v.bill_allocations[0].bill_name, "DB-INV-001");
            assert_eq!(v.reconciled_date.as_deref(), Some("2026-11-30"));
            assert!(c.edit_logs.iter().any(|el| el.entity_id == "v_test_db"));
        }

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);
    }

    #[test]
    fn test_pausable_chunked_migration_resumes_from_last_migrated_id() {
        let ws = create_default_workspace();
        let db_path = std::env::temp_dir().join("tcraft_chunk_mig_test.db");
        let _ = fs::remove_file(&db_path);
        save_workspace_to_sqlite(&db_path, &ws).unwrap();

        // Step 1: Migrate 2 rows at a time
        let s1 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 2).unwrap();
        assert_eq!(s1.processed_rows, 2);
        assert!(s1.total_rows >= 4);
        assert_eq!(s1.status, "Paused");

        // Step 2: Pause & resume from last_migrated_rowid
        let s2 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 2).unwrap();
        assert_eq!(s2.processed_rows, 4.min(s2.total_rows));

        // Step 3: Finish remaining chunks
        let s3 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 1000).unwrap();
        assert_eq!(s3.status, "Completed");
        assert_eq!(s3.processed_rows, s3.total_rows);

        let _ = fs::remove_file(&db_path);
    }
}
