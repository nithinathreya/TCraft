use crate::accounting::compute_financials;
use crate::api_server::{spawn_api_server_thread, ApiServerHandle};
use crate::audit::{run_indian_audit, AuditPeriodKind};
use crate::bill_allocation::{get_payables_ageing_report, get_receivables_ageing_report};
use crate::calculator::evaluate_accounting_expr;
use crate::excel_export::export_invoices_to_excel;
use crate::gst::{compute_gstr1, compute_gstr3b, compute_line_gst, is_inter_state, round2, state_name_from_code};
use crate::hsn_sac::search_hsn_sac;
use crate::lan_sync::list_local_lan_ips;
use crate::models::{
    DrCr, Employee, InvoiceTemplate, Voucher, VoucherItemLine, VoucherLedgerEntry, VoucherMode,
    VoucherType,
};
use crate::pdf_export::export_invoice_pdf;
use crate::pos::{lookup_stock_item_by_barcode, post_pos_sale_voucher, PosCartLine, PosTender};
use crate::sample_data::{load_workspace, save_workspace};
use crate::sqlite_store::sqlite_db_path;
use crate::theme_engine::UiSizePreset;
use crate::whatsapp_share::{build_whatsapp_invoice_text, build_whatsapp_wa_me_url};
use crate::xml_exchange::export_ledgers_to_xml;
use axum::{routing::{get, post}, Json, Router};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static MCP_WEBHOOK_HANDLE: OnceLock<Mutex<Option<ApiServerHandle>>> = OnceLock::new();

fn mcp_webhook_slot() -> &'static Mutex<Option<ApiServerHandle>> {
    MCP_WEBHOOK_HANDLE.get_or_init(|| Mutex::new(None))
}

/// Handle to a running in-app HTTP MCP server (`POST /mcp`, `GET /mcp/health`).
pub struct McpServerHandle {
    pub url: String,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl McpServerHandle {
    /// Signals graceful shutdown and waits for the MCP server thread to exit.
    pub fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(jh) = self.join_handle.take() {
            let _ = jh.join();
        }
    }
}

/// Starts the built-in MCP JSON-RPC 2.0 HTTP server on `127.0.0.1:<port>`.
pub fn spawn_mcp_server_thread(port: u16) -> Result<McpServerHandle, String> {
    let addr = format!("127.0.0.1:{}", port);
    let std_listener = std::net::TcpListener::bind(&addr)
        .map_err(|e| format!("Failed to bind MCP server on {}: {}", addr, e))?;
    let bound_addr = std_listener
        .local_addr()
        .map_err(|e| format!("Failed to inspect MCP listener address: {}", e))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to configure MCP listener {}: {}", addr, e))?;

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let join_handle = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async move {
            let app = Router::new()
                .route("/mcp/health", get(|| async { Json(json!({ "status": "ok", "server": "tcraft-mcp" })) }))
                .route(
                    "/mcp",
                    post(|headers: axum::http::HeaderMap, Json(req): Json<Value>| async move {
                        let host_ok = headers
                            .get("host")
                            .and_then(|v| v.to_str().ok())
                            .map(|h| {
                                let host_only = h.split(':').next().unwrap_or("");
                                host_only.eq_ignore_ascii_case("localhost") || host_only == "127.0.0.1"
                            })
                            .unwrap_or(true);
                        if !host_ok {
                            return (
                                axum::http::StatusCode::FORBIDDEN,
                                Json(json!({ "jsonrpc": "2.0", "error": { "code": -32000, "message": "Forbidden Host header" } })),
                            );
                        }
                        let resp = handle_mcp_request(&req).unwrap_or_else(|| json!({ "jsonrpc": "2.0", "result": null }));
                        (axum::http::StatusCode::OK, Json(resp))
                    }),
                );
            if let Ok(listener) = tokio::net::TcpListener::from_std(std_listener) {
                let _ = axum::serve(listener, app)
                    .with_graceful_shutdown(async move {
                        let _ = shutdown_rx.await;
                    })
                    .await;
            }
        });
    });

    Ok(McpServerHandle {
        url: format!("http://{}", bound_addr),
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

pub fn handle_mcp_request(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(json!({}));

    // Notifications have no id and expect no response
    id.as_ref()?;

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "tcraft-mcp", "version": "0.1.0" }
        })),
        "tools/list" => Ok(json!({ "tools": mcp_tools_schema() })),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_mcp_tool(name, &args) {
                Ok(text) => Ok(json!({
                    "content": [{ "type": "text", "text": text }]
                })),
                Err(err) => Ok(json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": err }]
                })),
            }
        }
        "ping" => Ok(json!({})),
        _ => Err((-32601, format!("Method not found: {}", method))),
    };

    match result {
        Ok(res) => Some(json!({ "jsonrpc": "2.0", "id": id, "result": res })),
        Err((code, msg)) => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": msg }
        })),
    }
}

pub fn run_mcp_stdio() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = line_res.map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_mcp_request(&req),
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": format!("Parse error: {}", e) }
            })),
        };
        if let Some(r) = resp {
            let s = serde_json::to_string(&r).map_err(|e| e.to_string())?;
            writeln!(out, "{}", s).map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn mcp_tools_schema() -> Vec<Value> {
    vec![
        json!({
            "name": "list_companies",
            "description": "List all companies in TCraft, including active company ID, GSTIN, state, and bank UPI IDs.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "switch_company",
            "description": "Switch the active company by company_id.",
            "inputSchema": {
                "type": "object",
                "properties": { "company_id": { "type": "string" } },
                "required": ["company_id"]
            }
        }),
        json!({
            "name": "get_financial_summary",
            "description": "Get live Trial Balance totals, Sales, Purchases, Gross Profit, Net Profit, Cash & Bank, and Closing Stock for the active company.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "get_gst_returns",
            "description": "Compute Indian GSTR-1 and GSTR-3B summaries for a period prefix (e.g. '2026-11' or empty for all).",
            "inputSchema": {
                "type": "object",
                "properties": { "period_prefix": { "type": "string" } }
            }
        }),
        json!({
            "name": "list_vouchers",
            "description": "List vouchers in the active company, optionally filtered by date range.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "from_date": { "type": "string" },
                    "to_date": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "create_sales_voucher",
            "description": "Create a GST-compliant Sales Invoice voucher with automatic CGST/SGST or IGST calculation.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "party_name": { "type": "string" },
                    "item_name": { "type": "string" },
                    "qty": { "type": "number" },
                    "rate": { "type": "number" },
                    "date": { "type": "string" }
                },
                "required": ["qty", "rate"]
            }
        }),
        json!({
            "name": "add_employee",
            "description": "Add an employee to Indian Payroll with Basic, HRA, Conveyance, PF, ESIC, PT, and TDS.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "designation": { "type": "string" },
                    "monthly_basic": { "type": "number" },
                    "hra": { "type": "number" }
                },
                "required": ["name", "monthly_basic"]
            }
        }),
        json!({
            "name": "export_invoices_excel",
            "description": "Export invoices within a date range (YYYY-MM-DD) to an ICAI/TCraft compliant .xlsx Excel file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "output_path": { "type": "string" },
                    "from_date": { "type": "string" },
                    "to_date": { "type": "string" }
                },
                "required": ["output_path"]
            }
        }),
        json!({
            "name": "export_invoice_pdf",
            "description": "Export a voucher as a PDF invoice with embedded UPI QR code.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "voucher_number": { "type": "string" },
                    "output_path": { "type": "string" },
                    "template": { "type": "string", "enum": ["classic", "modern", "compact", "detailed"] }
                },
                "required": ["output_path"]
            }
        }),
        json!({
            "name": "prepare_audit_report",
            "description": "Run a Yearly or Quarterly (Q1-Q4) Indian Accounting Standard (Ind AS / Schedule III / Sec 40A(3) / GST / MCA Edit Log) audit check.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "period": { "type": "string", "enum": ["yearly", "q1", "q2", "q3", "q4"] },
                    "fy_start_year": { "type": "integer" }
                }
            }
        }),
        json!({
            "name": "start_webhook_server",
            "description": "Start the built-in Axum JSON API & PrimeBanking Webhook server on the configured or specified port.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "port": { "type": "integer" }
                }
            }
        }),
        json!({
            "name": "stop_webhook_server",
            "description": "Gracefully stop the running Axum JSON API & PrimeBanking Webhook server.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "search_hsn_sac",
            "description": "Search the 22,616-code Indian GST HSN/SAC master directory by code or description.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer" }
                },
                "required": ["query"]
            }
        }),
        json!({
            "name": "pos_lookup_barcode",
            "description": "Lookup a Stock Item in the active company by barcode, SKU/ID, or item name.",
            "inputSchema": {
                "type": "object",
                "properties": { "query": { "type": "string" } },
                "required": ["query"]
            }
        }),
        json!({
            "name": "create_pos_sale",
            "description": "Post a POS Sale voucher with optional barcode/item lookup, qty, rate, and Cash/UPI/Card tender.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item_query": { "type": "string" },
                    "qty": { "type": "number" },
                    "rate": { "type": "number" },
                    "tender_mode": { "type": "string", "enum": ["cash", "upi", "card"] },
                    "party_name": { "type": "string" }
                },
                "required": ["qty"]
            }
        }),
        json!({
            "name": "list_ledgers_and_stock",
            "description": "List ledgers and stock items (with HSN/SAC, barcode, GST %, closing qty) in the active company.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "evaluate_calculator",
            "description": "Evaluate an accounting/percentage expression (e.g. '50000 + 18%').",
            "inputSchema": {
                "type": "object",
                "properties": { "expression": { "type": "string" } },
                "required": ["expression"]
            }
        }),
        json!({
            "name": "get_bill_aging",
            "description": "Compute bill-wise Receivables and Payables aging buckets (0-30, 31-60, 61-90, >90 days).",
            "inputSchema": {
                "type": "object",
                "properties": { "as_of_date": { "type": "string" } }
            }
        }),
        json!({
            "name": "export_ledgers_xml",
            "description": "Export company ledgers in TCraft XML envelope format.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "build_whatsapp_invoice_share",
            "description": "Build a formatted WhatsApp invoice message and wa.me share URL for a voucher.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "voucher_number": { "type": "string" },
                    "phone": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "get_ui_settings",
            "description": "Get current Theme, Font Family, Font Size (px/scale), and Content/UI Size settings.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "update_ui_settings",
            "description": "Update Font Size (font_size_px or font_scale), Content/UI Size (content_scale), size_preset (compact/standard/comfortable/large/extra_large), dark_mode, or compact_mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "font_size_px": { "type": "number" },
                    "font_scale": { "type": "number" },
                    "content_scale": { "type": "number" },
                    "size_preset": { "type": "string", "enum": ["compact", "standard", "comfortable", "large", "extra_large"] },
                    "dark_mode": { "type": "boolean" },
                    "compact_mode": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "get_lan_status",
            "description": "List detected local LAN IPv4 interfaces and active Remote Access grant count.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "audit_ui_layout",
            "description": "Audit all UI spacing, typography, control heights, card margins, and modal bounds against viewport dimensions.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "viewport_width": { "type": "number" },
                    "viewport_height": { "type": "number" }
                }
            }
        }),
    ]
}

fn validate_mcp_export_path(raw: &str, required_ext: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Export path cannot be empty".into());
    }
    let candidate = PathBuf::from(trimmed);
    for comp in candidate.components() {
        if matches!(comp, std::path::Component::ParentDir) {
            return Err("Path traversal ('..') is not allowed in MCP export path".into());
        }
    }
    let ext_ok = candidate
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(required_ext))
        .unwrap_or(false);
    if !ext_ok {
        return Err(format!("Export path must have .{} extension", required_ext));
    }
    let resolved = if candidate.is_absolute() {
        candidate
    } else {
        std::env::temp_dir().join("tcraft_exports").join(candidate)
    };
    if let Some(parent) = resolved.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Invalid export directory: {}", e))?;
        let canon_parent = std::fs::canonicalize(parent).map_err(|e| e.to_string())?;
        let canon_tmp = std::fs::canonicalize(std::env::temp_dir()).ok();
        let home_dir = directories::UserDirs::new()
            .and_then(|u| std::fs::canonicalize(u.home_dir()).ok());
        let allowed = canon_tmp.as_ref().is_some_and(|t| canon_parent.starts_with(t))
            || home_dir.as_ref().is_some_and(|h| canon_parent.starts_with(h));
        if !allowed {
            return Err("MCP export path must reside under user home or temp directory".into());
        }
        if let Some(fname) = resolved.file_name() {
            return Ok(canon_parent.join(fname));
        }
    }
    Err("Invalid MCP export path".into())
}

fn call_mcp_tool(name: &str, args: &Value) -> Result<String, String> {
    let mut ws = load_workspace();

    match name {
        "list_companies" => {
            let list: Vec<Value> = ws
                .companies
                .iter()
                .map(|c| {
                    json!({
                        "id": c.id,
                        "name": c.name,
                        "gstin": c.features.gstin,
                        "state": c.state,
                        "state_code": c.state_code,
                        "active": c.id == ws.active_company_id,
                        "bank_upi_ids": c.bank_accounts.iter().map(|b| b.upi_id.clone()).collect::<Vec<_>>()
                    })
                })
                .collect();
            serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
        }
        "switch_company" => {
            let cid = args
                .get("company_id")
                .and_then(|v| v.as_str())
                .ok_or("Missing company_id")?;
            if !ws.companies.iter().any(|c| c.id == cid) {
                return Err(format!("Company '{}' not found", cid));
            }
            ws.active_company_id = cid.to_string();
            save_workspace(&ws)?;
            Ok(format!("Switched active company to {}", cid))
        }
        "get_financial_summary" => {
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .unwrap_or(&ws.companies[0]);
            let fin = compute_financials(comp, false);
            serde_json::to_string_pretty(&json!({
                "company": comp.name,
                "sales_total": fin.sales_total,
                "purchase_total": fin.purchase_total,
                "gross_profit": fin.gross_profit,
                "net_profit": fin.net_profit,
                "cash_and_bank": fin.cash_and_bank,
                "closing_stock_value": fin.closing_stock_value,
                "total_assets": fin.total_assets,
                "total_liabilities": fin.total_liabilities,
                "trial_balance_dr": fin.total_closing_dr,
                "trial_balance_cr": fin.total_closing_cr
            }))
            .map_err(|e| e.to_string())
        }
        "get_gst_returns" => {
            let period = args
                .get("period_prefix")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .unwrap_or(&ws.companies[0]);
            let g1 = compute_gstr1(comp, period);
            let g3b = compute_gstr3b(comp, period);
            serde_json::to_string_pretty(&json!({
                "gstr1": g1,
                "gstr3b": g3b
            }))
            .map_err(|e| e.to_string())
        }
        "list_vouchers" => {
            let from = args.get("from_date").and_then(|v| v.as_str()).unwrap_or("");
            let to = args.get("to_date").and_then(|v| v.as_str()).unwrap_or("");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .unwrap_or(&ws.companies[0]);
            let list: Vec<Value> = comp
                .vouchers
                .iter()
                .filter(|v| (from.is_empty() || v.date.as_str() >= from) && (to.is_empty() || v.date.as_str() <= to))
                .map(|v| {
                    json!({
                        "id": v.id,
                        "voucher_number": v.voucher_number,
                        "type": v.voucher_type.label(),
                        "date": v.date,
                        "taxable": v.total_taxable,
                        "cgst": v.total_cgst,
                        "sgst": v.total_sgst,
                        "igst": v.total_igst,
                        "grand_total": v.grand_total
                    })
                })
                .collect();
            serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
        }
        "create_sales_voucher" => {
            let qty = args.get("qty").and_then(|v| v.as_f64()).unwrap_or(1.0);
            let rate = args.get("rate").and_then(|v| v.as_f64()).unwrap_or(1000.0);
            let date = args
                .get("date")
                .and_then(|v| v.as_str())
                .unwrap_or("2026-11-27")
                .to_string();
            let party_hint = args.get("party_name").and_then(|v| v.as_str()).unwrap_or("");
            let item_hint = args.get("item_name").and_then(|v| v.as_str()).unwrap_or("");

            let idx = ws
                .companies
                .iter()
                .position(|c| c.id == ws.active_company_id)
                .unwrap_or(0);
            let comp = &mut ws.companies[idx];

            let party = comp
                .ledgers
                .iter()
                .find(|l| !party_hint.is_empty() && l.name.to_lowercase().contains(&party_hint.to_lowercase()))
                .or_else(|| comp.ledgers.iter().find(|l| l.group == "Sundry Debtors"))
                .cloned()
                .ok_or("No party ledger found")?;
            let item = comp
                .stock_items
                .iter()
                .find(|i| !item_hint.is_empty() && i.name.to_lowercase().contains(&item_hint.to_lowercase()))
                .or_else(|| comp.stock_items.first())
                .cloned()
                .ok_or("No stock item found")?;

            let inter = is_inter_state(&comp.state_code, &party.state_code);
            let (taxable, cgst, sgst, igst, cess, total) = compute_line_gst(
                qty,
                rate,
                0.0,
                item.gst_rate,
                item.cess_rate,
                inter,
                comp.features.enable_gst,
            );
            let count = comp
                .vouchers
                .iter()
                .filter(|v| v.voucher_type == VoucherType::Sales)
                .count()
                + 1;
            let vno = format!("INV/26-27/{:03}", count);
            let sales_id = comp
                .ledgers
                .iter()
                .find(|l| l.group == "Sales Accounts")
                .map(|l| l.id.clone())
                .unwrap_or_default();

            let mut entries = vec![
                VoucherLedgerEntry { ledger_id: party.id.clone(), drcr: DrCr::Dr, amount: total, cost_centre: String::new() },
                VoucherLedgerEntry { ledger_id: sales_id.clone(), drcr: DrCr::Cr, amount: taxable, cost_centre: String::new() },
            ];
            if cgst > 0.0 {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "CGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: DrCr::Cr, amount: cgst, cost_centre: String::new() });
                }
            }
            if sgst > 0.0 {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "SGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: DrCr::Cr, amount: sgst, cost_centre: String::new() });
                }
            }
            if igst > 0.0 {
                if let Some(l) = comp.ledgers.iter().find(|l| l.name == "IGST") {
                    entries.push(VoucherLedgerEntry { ledger_id: l.id.clone(), drcr: DrCr::Cr, amount: igst, cost_centre: String::new() });
                }
            }

            let v = Voucher {
                id: format!("v_mcp_{}", chrono::Utc::now().timestamp_millis()),
                voucher_type: VoucherType::Sales,
                voucher_number: vno.clone(),
                date,
                mode: VoucherMode::ItemInvoice,
                party_ledger_id: party.id,
                sales_or_purchase_ledger_id: sales_id,
                place_of_supply: state_name_from_code(&party.state_code).into(),
                place_of_supply_code: party.state_code,
                reverse_charge: false,
                is_post_dated: false,
                is_optional: false,
                is_cancelled: false,
                entries,
                items: vec![VoucherItemLine {
                    stock_item_id: item.id,
                    description: item.name,
                    hsn_sac: item.hsn_sac,
                    godown: item.godown,
                    qty,
                    unit: item.unit,
                    rate,
                    discount_pct: 0.0,
                    taxable_value: taxable,
                    gst_rate: item.gst_rate,
                    cgst,
                    sgst,
                    igst,
                    cess,
                    total,
                }],
                total_taxable: taxable,
                total_cgst: cgst,
                total_sgst: sgst,
                total_igst: igst,
                total_cess: cess,
                grand_total: round2(total),
                narration: "Created via TCraft MCP".into(),
                irn: String::new(),
                ack_no: String::new(),
                ack_date: String::new(),
                eway_bill_no: String::new(),
                bank_account_id: comp.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_default(),
                cheque_no: String::new(),
                reconciled_date: None,
                bank_ref: String::new(),
                bill_allocations: Vec::new(),
                bank_tx_type: crate::models::BankTransactionType::Cheque,
                round_off: 0.0,
            };
            comp.vouchers.push(v);
            save_workspace(&ws)?;
            Ok(format!("Created Sales Voucher {} (Grand Total: INR {:.2})", vno, total))
        }
        "add_employee" => {
            let emp_name = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or("Missing employee name")?;
            let basic = args
                .get("monthly_basic")
                .and_then(|v| v.as_f64())
                .ok_or("Missing monthly_basic")?;
            let hra = args
                .get("hra")
                .and_then(|v| v.as_f64())
                .unwrap_or(round2(basic * 0.4));
            let desig = args
                .get("designation")
                .and_then(|v| v.as_str())
                .unwrap_or("Associate");

            let idx = ws
                .companies
                .iter()
                .position(|c| c.id == ws.active_company_id)
                .unwrap_or(0);
            ws.companies[idx].employees.push(Employee {
                id: format!("emp_mcp_{}", chrono::Utc::now().timestamp_millis()),
                name: emp_name.into(),
                group: "Operations".into(),
                designation: desig.into(),
                pan: String::new(),
                uan: String::new(),
                esi_number: String::new(),
                bank_account: String::new(),
                ifsc_code: String::new(),
                monthly_basic: basic,
                hra,
                conveyance: 2000.0,
                pf_applicable: true,
                esi_applicable: basic + hra <= 21_000.0,
                pt_applicable: true,
                tds_monthly: 0.0,
            });
            save_workspace(&ws)?;
            Ok(format!("Added employee '{}' (Basic: INR {:.2}, HRA: INR {:.2})", emp_name, basic, hra))
        }
        "export_invoices_excel" => {
            let out = args
                .get("output_path")
                .and_then(|v| v.as_str())
                .ok_or("Missing output_path")?;
            let safe_out = validate_mcp_export_path(out, "xlsx")?;
            let from = args.get("from_date").and_then(|v| v.as_str()).unwrap_or("");
            let to = args.get("to_date").and_then(|v| v.as_str()).unwrap_or("");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let count = export_invoices_to_excel(&safe_out, comp, from, to)?;
            Ok(format!("Exported {} invoices to {}", count, safe_out.display()))
        }
        "export_invoice_pdf" => {
            let out = args
                .get("output_path")
                .and_then(|v| v.as_str())
                .ok_or("Missing output_path")?;
            let safe_out = validate_mcp_export_path(out, "pdf")?;
            let vno = args.get("voucher_number").and_then(|v| v.as_str()).unwrap_or("");
            let tpl = match args.get("template").and_then(|v| v.as_str()).unwrap_or("classic") {
                "modern" => InvoiceTemplate::ModernMinimal,
                "compact" => InvoiceTemplate::CompactPos,
                "detailed" => InvoiceTemplate::DetailedGstEInvoice,
                _ => InvoiceTemplate::ClassicTaxInvoice,
            };
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let v = comp
                .vouchers
                .iter()
                .find(|x| vno.is_empty() || x.voucher_number == vno)
                .ok_or("Voucher not found")?;
            let bank = comp.bank_accounts.first();
            export_invoice_pdf(&safe_out, comp, v, tpl, bank)?;
            Ok(format!("Exported {} to {}", v.voucher_number, safe_out.display()))
        }
        "prepare_audit_report" => {
            let p = match args.get("period").and_then(|v| v.as_str()).unwrap_or("yearly") {
                "q1" => AuditPeriodKind::Q1AprJun,
                "q2" => AuditPeriodKind::Q2JulSep,
                "q3" => AuditPeriodKind::Q3OctDec,
                "q4" => AuditPeriodKind::Q4JanMar,
                _ => AuditPeriodKind::Yearly,
            };
            let fy = args.get("fy_start_year").and_then(|v| v.as_i64()).unwrap_or(2026) as i32;
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let rep = run_indian_audit(comp, p, fy);
            serde_json::to_string_pretty(&rep).map_err(|e| e.to_string())
        }
        "start_webhook_server" => {
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let port = args
                .get("port")
                .and_then(|v| v.as_u64())
                .map(|p| p as u16)
                .unwrap_or(comp.portals.webhook_port);
            let secret = comp.portals.webhook_secret.clone();
            let mut slot = mcp_webhook_slot().lock().map_err(|e| e.to_string())?;
            if let Some(existing) = slot.as_ref() {
                return Ok(format!("Axum Webhook server already running at {}", existing.url));
            }
            let handle = spawn_api_server_thread(sqlite_db_path(), port, secret)?;
            let url = handle.url.clone();
            *slot = Some(handle);
            Ok(format!("Started Axum JSON API & Webhook server at {}", url))
        }
        "stop_webhook_server" => {
            let mut slot = mcp_webhook_slot().lock().map_err(|e| e.to_string())?;
            if let Some(handle) = slot.take() {
                let url = handle.url.clone();
                handle.stop();
                Ok(format!("Stopped Axum JSON API & Webhook server ({})", url))
            } else {
                Ok("Axum JSON API & Webhook server is not currently running".to_string())
            }
        }
        "search_hsn_sac" => {
            let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20).min(100) as usize;
            let matches = search_hsn_sac(q);
            let total = matches.len();
            let rows: Vec<Value> = matches
                .into_iter()
                .take(limit)
                .map(|e| {
                    json!({
                        "code": e.code,
                        "type": if e.is_service { "SAC" } else { "HSN" },
                        "description": e.description,
                        "gst_rate": e.gst_rate,
                        "unit": e.unit,
                    })
                })
                .collect();
            serde_json::to_string_pretty(&json!({ "total_matches": total, "results": rows }))
                .map_err(|e| e.to_string())
        }
        "pos_lookup_barcode" => {
            let q = args.get("query").and_then(|v| v.as_str()).ok_or("Missing query")?;
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let item = lookup_stock_item_by_barcode(comp, q)
                .ok_or_else(|| format!("No stock item matched barcode/query '{}'", q))?;
            serde_json::to_string_pretty(&json!({
                "id": item.id,
                "name": item.name,
                "barcode": item.barcode,
                "hsn_sac": item.hsn_sac,
                "unit": item.unit,
                "gst_rate": item.gst_rate,
                "opening_rate": item.opening_rate,
                "opening_qty": item.opening_qty,
            }))
            .map_err(|e| e.to_string())
        }
        "create_pos_sale" => {
            let qty = args.get("qty").and_then(|v| v.as_f64()).unwrap_or(1.0);
            if !qty.is_finite() || qty <= 0.0 {
                return Err("qty must be positive".into());
            }
            let item_query = args.get("item_query").and_then(|v| v.as_str()).unwrap_or("");
            let tender_mode = args.get("tender_mode").and_then(|v| v.as_str()).unwrap_or("cash");
            let party_name = args.get("party_name").and_then(|v| v.as_str()).unwrap_or("Walk-in Customer");
            let active_id = ws.active_company_id.clone();
            let comp = ws
                .companies
                .iter_mut()
                .find(|c| c.id == active_id)
                .ok_or("No active company")?;
            let matched = if !item_query.is_empty() {
                lookup_stock_item_by_barcode(comp, item_query).cloned()
            } else {
                comp.stock_items.first().cloned()
            };
            let (item_id, item_name, hsn_sac, unit, default_rate, gst_rate) = if let Some(it) = matched {
                (it.id, it.name, it.hsn_sac, it.unit, it.opening_rate.max(100.0), it.gst_rate)
            } else {
                ("pos_item".into(), "POS Item".into(), "8471".into(), "NOS".into(), 100.0, 18.0)
            };
            let rate = args.get("rate").and_then(|v| v.as_f64()).unwrap_or(default_rate);
            let lines = vec![PosCartLine {
                item_id,
                item_name,
                hsn_sac,
                unit,
                qty,
                rate,
                discount_pct: 0.0,
                gst_rate,
            }];
            let tot = crate::pos::compute_pos_cart_totals(&lines, false);
            let mut tender = PosTender::default();
            match tender_mode {
                "upi" => tender.upi_amount = tot.grand_total,
                "card" => tender.card_amount = tot.grand_total,
                _ => tender.cash_amount = tot.grand_total,
            }
            let party_id = comp
                .ledgers
                .iter()
                .find(|l| l.name.eq_ignore_ascii_case("Cash") || l.group == "Cash-in-Hand")
                .map(|l| l.id.clone())
                .unwrap_or_else(|| "l_cash".into());
            let (v, change) = post_pos_sale_voucher(
                comp,
                &lines,
                &party_id,
                party_name,
                &tender,
                false,
                "mcp_cashier",
                None,
            )?;
            save_workspace(&ws)?;
            Ok(format!("Created POS invoice {} (Total: INR {:.2}, Change: INR {:.2}, Mode: {})", v.voucher_number, tot.grand_total, change, tender_mode))
        }
        "list_ledgers_and_stock" => {
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let ledgers: Vec<Value> = comp
                .ledgers
                .iter()
                .map(|l| json!({ "id": l.id, "name": l.name, "group": l.group, "gstin": l.gstin }))
                .collect();
            let stock: Vec<Value> = comp
                .stock_items
                .iter()
                .map(|s| json!({ "id": s.id, "name": s.name, "barcode": s.barcode, "hsn_sac": s.hsn_sac, "gst_rate": s.gst_rate, "rate": s.opening_rate }))
                .collect();
            serde_json::to_string_pretty(&json!({ "ledgers": ledgers, "stock_items": stock }))
                .map_err(|e| e.to_string())
        }
        "evaluate_calculator" => {
            let expr = args.get("expression").and_then(|v| v.as_str()).ok_or("Missing expression")?;
            let val = evaluate_accounting_expr(expr)?;
            Ok(format!("{} = {:.2}", expr.trim(), val))
        }
        "get_bill_aging" => {
            let as_of = args.get("as_of_date").and_then(|v| v.as_str()).unwrap_or("2026-12-09");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let recv = get_receivables_ageing_report(comp, as_of);
            let pay = get_payables_ageing_report(comp, as_of);
            serde_json::to_string_pretty(&json!({ "receivables": recv, "payables": pay }))
                .map_err(|e| e.to_string())
        }
        "export_ledgers_xml" => {
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            Ok(export_ledgers_to_xml(comp))
        }
        "build_whatsapp_invoice_share" => {
            let vno = args.get("voucher_number").and_then(|v| v.as_str()).unwrap_or("");
            let phone = args.get("phone").and_then(|v| v.as_str()).unwrap_or("");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .or_else(|| ws.companies.first())
                .ok_or("No company configured")?;
            let v = comp
                .vouchers
                .iter()
                .find(|x| vno.is_empty() || x.voucher_number == vno)
                .ok_or("Voucher not found")?;
            let text = build_whatsapp_invoice_text(comp, v);
            let url = build_whatsapp_wa_me_url(phone, &ws.whatsapp.default_country_code, &text);
            serde_json::to_string_pretty(&json!({ "voucher": v.voucher_number, "message": text, "wa_me_url": url }))
                .map_err(|e| e.to_string())
        }
        "get_ui_settings" => {
            let t = &ws.theme;
            serde_json::to_string_pretty(&json!({
                "preset": t.preset.label(),
                "dark_mode": t.dark_mode,
                "compact_mode": t.compact_mode,
                "font_family": format!("{:?}", t.font_family),
                "font_scale": t.font_scale,
                "font_size_px": t.body_font_px(),
                "content_scale": t.content_scale,
                "input_height": t.input_height,
                "input_width": t.input_width,
                "button_height": t.button_height,
            }))
            .map_err(|e| e.to_string())
        }
        "update_ui_settings" => {
            if let Some(p) = args.get("size_preset").and_then(|v| v.as_str()) {
                let preset = match p {
                    "compact" => UiSizePreset::Compact,
                    "comfortable" => UiSizePreset::Comfortable,
                    "large" => UiSizePreset::Large,
                    "extra_large" => UiSizePreset::ExtraLarge,
                    _ => UiSizePreset::Standard,
                };
                ws.theme.apply_ui_size_preset(preset);
            }
            if let Some(px) = args.get("font_size_px").and_then(|v| v.as_f64()) {
                ws.theme.set_body_font_px(px as f32);
            }
            if let Some(fs) = args.get("font_scale").and_then(|v| v.as_f64()) {
                ws.theme.font_scale = (fs as f32).clamp(0.75, 1.60);
            }
            if let Some(cs) = args.get("content_scale").and_then(|v| v.as_f64()) {
                ws.theme.content_scale = (cs as f32).clamp(0.75, 1.50);
            }
            if let Some(dm) = args.get("dark_mode").and_then(|v| v.as_bool()) {
                ws.theme.dark_mode = dm;
            }
            if let Some(cm) = args.get("compact_mode").and_then(|v| v.as_bool()) {
                ws.theme.compact_mode = cm;
            }
            save_workspace(&ws)?;
            serde_json::to_string_pretty(&json!({
                "status": "updated",
                "font_size_px": ws.theme.body_font_px(),
                "font_scale": ws.theme.font_scale,
                "content_scale": ws.theme.content_scale,
                "dark_mode": ws.theme.dark_mode,
                "compact_mode": ws.theme.compact_mode,
            }))
            .map_err(|e| e.to_string())
        }
        "get_lan_status" => {
            let ips: Vec<Value> = list_local_lan_ips()
                .into_iter()
                .map(|(iface, ip)| json!({ "interface": iface, "ip": ip }))
                .collect();
            let active_grants = ws.remote_grants.iter().filter(|g| g.active).count();
            serde_json::to_string_pretty(&json!({
                "lan_bind_all_interfaces": ws.lan_bind_all_interfaces,
                "active_grants": active_grants,
                "local_ips": ips,
            }))
            .map_err(|e| e.to_string())
        }
        "audit_ui_layout" => {
            let vw = args.get("viewport_width").and_then(|v| v.as_f64()).unwrap_or(1360.0) as f32;
            let vh = args.get("viewport_height").and_then(|v| v.as_f64()).unwrap_or(860.0) as f32;
            let pal = crate::ui_engine::UiPalette::from_theme(&ws.theme, egui::Color32::BLACK);
            let mut warnings: Vec<String> = Vec::new();
            if pal.input_height < pal.body_font_size + 8.0 {
                warnings.push(format!("input_height ({:.1}) too tight for font ({:.1})", pal.input_height, pal.body_font_size));
            }
            if pal.button_height < pal.body_font_size + 8.0 {
                warnings.push(format!("button_height ({:.1}) too tight for font ({:.1})", pal.button_height, pal.body_font_size));
            }
            if pal.card_margin < 6.0 {
                warnings.push(format!("card_margin ({:.1}) < 6px", pal.card_margin));
            }
            if pal.grid_spacing[0] < 6.0 || pal.grid_spacing[1] < 3.0 {
                warnings.push(format!("grid_spacing ({:?}) too tight", pal.grid_spacing));
            }
            let modal_max_w = (vw - 48.0).max(320.0);
            let modal_max_h = (vh - 140.0).max(220.0);
            serde_json::to_string_pretty(&json!({
                "passed": warnings.is_empty(),
                "warnings": warnings,
                "viewport": { "width": vw, "height": vh },
                "resolved_metrics": {
                    "body_font_size": pal.body_font_size,
                    "heading_font_size": pal.heading_font_size,
                    "font_scale": pal.font_scale,
                    "content_scale": pal.content_scale,
                    "input_height": pal.input_height,
                    "input_width": pal.input_width,
                    "button_height": pal.button_height,
                    "card_margin": pal.card_margin,
                    "grid_spacing": pal.grid_spacing,
                    "modal_safe_bounds": [modal_max_w, modal_max_h],
                }
            }))
            .map_err(|e| e.to_string())
        }
        _ => Err(format!("Unknown tool: {}", name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_server_handle_and_tools_schema() {
        let tools = mcp_tools_schema();
        assert!(tools.iter().any(|t| t["name"] == "start_webhook_server"));
        assert!(tools.iter().any(|t| t["name"] == "stop_webhook_server"));

        let init = handle_mcp_request(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize"
        }))
        .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "tcraft-mcp");

        let (tx_stop, rx_stop) = tokio::sync::oneshot::channel::<()>();
        let jh = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            rt.block_on(async move {
                let _ = rx_stop.await;
            });
        });
        let handle = McpServerHandle {
            url: "http://127.0.0.1:8788".into(),
            shutdown_tx: Some(tx_stop),
            join_handle: Some(jh),
        };
        assert_eq!(handle.url, "http://127.0.0.1:8788");
        handle.stop();
    }

    #[tokio::test]
    async fn test_live_mcp_server_exercises_all_features() {
        let handle = spawn_mcp_server_thread(0).expect("start live MCP server");
        let base = handle.url.clone();
        let client = reqwest::Client::new();

        // 1. Health & Initialize & tools/list
        let health = client.get(format!("{}/mcp/health", base)).send().await.unwrap();
        assert_eq!(health.status().as_u16(), 200);

        let list_resp: Value = client
            .post(format!("{}/mcp", base))
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        assert!(tools.len() >= 23, "Expected >=23 MCP tools, got {}", tools.len());

        // Helper closure to invoke an MCP tool over HTTP
        let call_tool = |name: &str, args: Value| {
            let client = client.clone();
            let url = format!("{}/mcp", base);
            let name = name.to_string();
            async move {
                let resp: Value = client
                    .post(&url)
                    .json(&json!({
                        "jsonrpc": "2.0",
                        "id": 2,
                        "method": "tools/call",
                        "params": { "name": name, "arguments": args }
                    }))
                    .send()
                    .await
                    .unwrap()
                    .json()
                    .await
                    .unwrap();
                assert!(
                    !resp["result"]["isError"].as_bool().unwrap_or(false),
                    "Tool '{}' returned error: {}",
                    name,
                    resp
                );
                resp["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap_or("")
                    .to_string()
            }
        };

        assert!(call_tool("list_companies", json!({})).await.contains("gstin"));
        assert!(call_tool("get_financial_summary", json!({})).await.contains("sales_total"));
        assert!(call_tool("get_gst_returns", json!({})).await.contains("gstr3b"));
        assert!(!call_tool("list_vouchers", json!({})).await.is_empty());
        assert!(call_tool("list_ledgers_and_stock", json!({})).await.contains("stock_items"));

        let hsn = call_tool("search_hsn_sac", json!({ "query": "01011010", "limit": 5 })).await;
        assert!(hsn.contains("HORSES"));
        let sac = call_tool("search_hsn_sac", json!({ "query": "996541", "limit": 5 })).await;
        assert!(sac.contains("Multimodal Transport"));

        let calc = call_tool("evaluate_calculator", json!({ "expression": "50000 + 18%" })).await;
        assert!(calc.contains("59000.00"));

        assert!(call_tool("get_bill_aging", json!({})).await.contains("receivables"));
        assert!(call_tool("export_ledgers_xml", json!({})).await.contains("<TCRAFT_ENVELOPE>"));
        assert!(call_tool("build_whatsapp_invoice_share", json!({ "phone": "9876543210" }))
            .await
            .contains("https://wa.me/"));
        assert!(call_tool("prepare_audit_report", json!({ "period": "yearly" }))
            .await
            .contains("checks"));
        assert!(call_tool("get_lan_status", json!({})).await.contains("local_ips"));

        let ui_before: Value = serde_json::from_str(&call_tool("get_ui_settings", json!({})).await).unwrap();
        assert!(ui_before.get("font_size_px").is_some());
        assert!(ui_before.get("content_scale").is_some());

        let layout_audit: Value = serde_json::from_str(
            &call_tool("audit_ui_layout", json!({ "viewport_width": 1360, "viewport_height": 860 })).await,
        )
        .unwrap();
        assert_eq!(layout_audit["passed"], true);

        // Export Excel & PDF via MCP into temp dir
        let xlsx_path = std::env::temp_dir().join("tcraft_mcp_test_invoices.xlsx");
        let pdf_path = std::env::temp_dir().join("tcraft_mcp_test_invoice.pdf");
        let _ = std::fs::remove_file(&xlsx_path);
        let _ = std::fs::remove_file(&pdf_path);
        assert!(call_tool("export_invoices_excel", json!({ "output_path": xlsx_path.to_string_lossy() }))
            .await
            .contains("Exported"));
        assert!(call_tool("export_invoice_pdf", json!({ "output_path": pdf_path.to_string_lossy() }))
            .await
            .contains("Exported"));
        assert!(xlsx_path.exists());
        assert!(pdf_path.exists());
        let _ = std::fs::remove_file(&xlsx_path);
        let _ = std::fs::remove_file(&pdf_path);

        handle.stop();
    }
}
