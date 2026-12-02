use crate::accounting::compute_financials;
use crate::audit::{run_indian_audit, AuditPeriodKind};
use crate::excel_export::export_invoices_to_excel;
use crate::gst::{compute_gstr1, compute_gstr3b, compute_line_gst, is_inter_state, round2, state_name_from_code};
use crate::models::{
    DrCr, Employee, InvoiceTemplate, Voucher, VoucherItemLine, VoucherLedgerEntry, VoucherMode,
    VoucherType,
};
use crate::pdf_export::export_invoice_pdf;
use crate::sample_data::{load_workspace, save_workspace};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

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
    ]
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
            let from = args.get("from_date").and_then(|v| v.as_str()).unwrap_or("");
            let to = args.get("to_date").and_then(|v| v.as_str()).unwrap_or("");
            let comp = ws
                .companies
                .iter()
                .find(|c| c.id == ws.active_company_id)
                .unwrap_or(&ws.companies[0]);
            let count = export_invoices_to_excel(&PathBuf::from(out), comp, from, to)?;
            Ok(format!("Exported {} invoices to {}", count, out))
        }
        "export_invoice_pdf" => {
            let out = args
                .get("output_path")
                .and_then(|v| v.as_str())
                .ok_or("Missing output_path")?;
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
                .unwrap_or(&ws.companies[0]);
            let v = comp
                .vouchers
                .iter()
                .find(|x| vno.is_empty() || x.voucher_number == vno)
                .ok_or("Voucher not found")?;
            let bank = comp.bank_accounts.first();
            export_invoice_pdf(&PathBuf::from(out), comp, v, tpl, bank)?;
            Ok(format!("Exported {} to {}", v.voucher_number, out))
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
                .unwrap_or(&ws.companies[0]);
            let rep = run_indian_audit(comp, p, fy);
            serde_json::to_string_pretty(&rep).map_err(|e| e.to_string())
        }
        _ => Err(format!("Unknown tool: {}", name)),
    }
}
