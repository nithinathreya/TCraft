use crate::gst::INDIAN_STATES;
use crate::models::{Company, DrCr, Ledger};

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if matches!(ch as u32, 0x00..=0x08 | 0x0B..=0x0C | 0x0E..=0x1F) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Single-pass XML entity unescaping (avoids double-unescaping `&amp;lt;` -> `<`).
fn xml_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp_idx) = rest.find('&') {
        out.push_str(&rest[..amp_idx]);
        let after = &rest[amp_idx..];
        if let Some(r) = after.strip_prefix("&amp;") {
            out.push('&');
            rest = r;
        } else if let Some(r) = after.strip_prefix("&lt;") {
            out.push('<');
            rest = r;
        } else if let Some(r) = after.strip_prefix("&gt;") {
            out.push('>');
            rest = r;
        } else if let Some(r) = after.strip_prefix("&quot;") {
            out.push('"');
            rest = r;
        } else if let Some(r) = after.strip_prefix("&apos;") {
            out.push('\'');
            rest = r;
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Exports all company ledgers into TCraft XML envelope format.
pub fn export_ledgers_to_xml(company: &Company) -> String {
    let mut ledgers: Vec<&Ledger> = company.ledgers.iter().collect();
    ledgers.sort_by(|a, b| a.name.cmp(&b.name));

    let mut out = String::from(
        "<TCRAFT_ENVELOPE>\n  <HEADER>\n    <TCRAFTREQUEST>Export Data</TCRAFTREQUEST>\n  </HEADER>\n  <BODY>\n    <IMPORTDATA>\n      <REQUESTDESC>\n        <REPORTNAME>All Masters</REPORTNAME>\n      </REQUESTDESC>\n      <REQUESTDATA>\n",
    );

    for l in ledgers {
        let signed_opening = match l.opening_drcr {
            DrCr::Dr => -l.opening_balance,
            DrCr::Cr => l.opening_balance,
        };
        let billwise = if l.maintain_bill_by_bill { "Yes" } else { "No" };
        let esc_name = xml_escape(&l.name);
        let esc_group = xml_escape(&l.group);
        let esc_gstin = xml_escape(&l.gstin);
        let esc_state = xml_escape(&l.state);

        out.push_str(&format!(
            "        <TCRAFTMESSAGE>\n          <LEDGER NAME=\"{esc_name}\">\n            <NAME>{esc_name}</NAME>\n            <PARENT>{esc_group}</PARENT>\n            <OPENINGBALANCE>{signed_opening:.2}</OPENINGBALANCE>\n            <ISBILLWISEON>{billwise}</ISBILLWISEON>\n            <GSTIN>{esc_gstin}</GSTIN>\n            <STATE>{esc_state}</STATE>\n          </LEDGER>\n        </TCRAFTMESSAGE>\n"
        ));
    }

    out.push_str("      </REQUESTDATA>\n    </IMPORTDATA>\n  </BODY>\n</TCRAFT_ENVELOPE>\n");
    out
}

fn extract_tag_value(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)? + start;
    Some(xml_unescape(block[start..end].trim()))
}

fn extract_attr_name(open_tag_line: &str) -> Option<String> {
    let idx = open_tag_line.find("NAME=\"")?;
    let rest = &open_tag_line[idx + 6..];
    let end = rest.find('"')?;
    Some(xml_unescape(rest[..end].trim()))
}

/// Parses and imports non-duplicate ledgers from a TCraft XML envelope.
pub fn import_ledgers_from_xml(company: &mut Company, xml_content: &str) -> Result<usize, String> {
    if !xml_content.contains("<LEDGER") {
        return Err("No <LEDGER> elements found in XML content".to_string());
    }

    let mut imported = 0usize;
    let mut cursor = 0usize;

    while let Some(rel_start) = xml_content[cursor..].find("<LEDGER") {
        let start = cursor + rel_start;
        let tag_end_rel = xml_content[start..]
            .find('>')
            .ok_or_else(|| "Malformed <LEDGER> start tag".to_string())?;
        let header_slice = &xml_content[start..start + tag_end_rel + 1];

        let close_rel = xml_content[start..]
            .find("</LEDGER>")
            .ok_or_else(|| "Unclosed <LEDGER> element".to_string())?;
        let block = &xml_content[start..start + close_rel];
        cursor = start + close_rel + "</LEDGER>".len();

        let name = extract_tag_value(block, "NAME")
            .filter(|s| !s.is_empty())
            .or_else(|| extract_attr_name(header_slice));

        let Some(name) = name else {
            continue;
        };
        if name.trim().is_empty() {
            continue;
        }

        if company
            .ledgers
            .iter()
            .any(|l| l.name.eq_ignore_ascii_case(&name))
        {
            continue;
        }

        let parent_raw = extract_tag_value(block, "PARENT").unwrap_or_else(|| "Sundry Debtors".into());
        let matched_group = company
            .groups
            .iter()
            .find(|g| g.name.eq_ignore_ascii_case(&parent_raw))
            .map(|g| g.name.clone())
            .unwrap_or_else(|| "Sundry Debtors".into());

        let raw_bal: f64 = extract_tag_value(block, "OPENINGBALANCE")
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(0.0);
        let opening_drcr = if raw_bal < 0.0 { DrCr::Dr } else { DrCr::Cr };
        let opening_balance = raw_bal.abs();

        let maintain_bill_by_bill = extract_tag_value(block, "ISBILLWISEON")
            .map(|v| v.eq_ignore_ascii_case("Yes"))
            .unwrap_or(false);

        let gstin = extract_tag_value(block, "GSTIN").unwrap_or_default().to_uppercase();
        let state_raw = extract_tag_value(block, "STATE").unwrap_or_default();
        let (state_code, state) = if !state_raw.is_empty() {
            INDIAN_STATES
                .iter()
                .find(|(_, n)| n.eq_ignore_ascii_case(&state_raw))
                .map(|(c, n)| ((*c).to_string(), (*n).to_string()))
                .unwrap_or_else(|| (company.state_code.clone(), state_raw))
        } else {
            (company.state_code.clone(), company.state.clone())
        };

        let is_bank = matched_group == "Bank Accounts";
        company.ledgers.push(Ledger {
            id: format!("l_xml_{}_{}", chrono::Utc::now().timestamp_millis(), imported),
            name,
            group: matched_group,
            opening_balance: crate::models::dec(opening_balance),
            opening_drcr,
            gstin,
            state,
            state_code,
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: crate::models::Decimal::ZERO,
            gst_rate: crate::models::Decimal::ZERO,
            is_bank_ledger: is_bank,
            maintain_bill_by_bill,
            default_credit_days: if maintain_bill_by_bill { 30 } else { 0 },
        });
        imported += 1;
    }

    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_blank_company;

    #[test]
    fn test_xml_roundtrip_import_export() {
        let mut comp1 = create_blank_company("c1", "Comp1", "Karnataka", "29", "29AABCT1234F1Z5");
        comp1.ledgers.push(Ledger {
            id: "l1".into(),
            name: "Alpha & Beta Traders".into(),
            group: "Sundry Debtors".into(),
            opening_balance: crate::models::dec(15000.0),
            opening_drcr: DrCr::Dr,
            gstin: "29AABCA1234F1Z1".into(),
            state: "Karnataka".into(),
            state_code: "29".into(),
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: crate::models::Decimal::ZERO,
            gst_rate: crate::models::Decimal::ZERO,
            is_bank_ledger: false,
            maintain_bill_by_bill: true,
            default_credit_days: 30,
        });

        let xml = export_ledgers_to_xml(&comp1);
        assert!(xml.contains("<TCRAFT_ENVELOPE>"));
        assert!(xml.contains("<TCRAFTREQUEST>Export Data</TCRAFTREQUEST>"));
        assert!(xml.contains("<TCRAFTMESSAGE>"));
        assert!(xml.contains("Alpha &amp; Beta Traders"));
        assert!(xml.contains("<OPENINGBALANCE>-15000.00</OPENINGBALANCE>"));
        assert!(xml.contains("<ISBILLWISEON>Yes</ISBILLWISEON>"));

        let mut comp2 = create_blank_company("c2", "Comp2", "Karnataka", "29", "29AABCT1234F1Z5");
        let count = import_ledgers_from_xml(&mut comp2, &xml).unwrap();
        assert!(count >= 1);
        let imported = comp2.ledgers.iter().find(|l| l.name == "Alpha & Beta Traders").unwrap();
        assert_eq!(imported.opening_balance, crate::models::dec(15000.0));
        assert_eq!(imported.opening_drcr, DrCr::Dr);
        assert!(imported.maintain_bill_by_bill);
    }
}
