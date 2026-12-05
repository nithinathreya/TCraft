use crate::models::{Company, GstRegistrationType, Voucher, VoucherType};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const INDIAN_STATES: &[(&str, &str)] = &[
    ("01", "Jammu and Kashmir"),
    ("02", "Himachal Pradesh"),
    ("03", "Punjab"),
    ("04", "Chandigarh"),
    ("05", "Uttarakhand"),
    ("06", "Haryana"),
    ("07", "Delhi"),
    ("08", "Rajasthan"),
    ("09", "Uttar Pradesh"),
    ("10", "Bihar"),
    ("11", "Sikkim"),
    ("12", "Arunachal Pradesh"),
    ("13", "Nagaland"),
    ("14", "Manipur"),
    ("15", "Mizoram"),
    ("16", "Tripura"),
    ("17", "Meghalaya"),
    ("18", "Assam"),
    ("19", "West Bengal"),
    ("20", "Jharkhand"),
    ("21", "Odisha"),
    ("22", "Chhattisgarh"),
    ("23", "Madhya Pradesh"),
    ("24", "Gujarat"),
    ("26", "Dadra & Nagar Haveli and Daman & Diu"),
    ("27", "Maharashtra"),
    ("29", "Karnataka"),
    ("30", "Goa"),
    ("31", "Lakshadweep"),
    ("32", "Kerala"),
    ("33", "Tamil Nadu"),
    ("34", "Puducherry"),
    ("35", "Andaman and Nicobar Islands"),
    ("36", "Telangana"),
    ("37", "Andhra Pradesh"),
    ("38", "Ladakh"),
    ("97", "Other Territory"),
];

pub fn state_name_from_code(code: &str) -> &'static str {
    INDIAN_STATES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| *n)
        .unwrap_or("Maharashtra")
}

pub fn validate_gstin(gstin: &str) -> Result<(), String> {
    let g = gstin.trim().to_uppercase();
    if g.is_empty() {
        return Ok(());
    }
    if g.len() != 15 {
        return Err(format!("GSTIN must be 15 characters (got {})", g.len()));
    }
    let bytes = g.as_bytes();
    if !bytes[0].is_ascii_digit() || !bytes[1].is_ascii_digit() {
        return Err("First 2 characters of GSTIN must be numeric State Code".into());
    }
    // Characters 3-7: 5 uppercase letters (PAN)
    if !bytes[2..7].iter().all(|b| b.is_ascii_uppercase()) {
        return Err("Characters 3-7 of GSTIN must be uppercase letters (PAN)".into());
    }
    // Characters 8-11: 4 digits (PAN)
    if !bytes[7..11].iter().all(|b| b.is_ascii_digit()) {
        return Err("Characters 8-11 of GSTIN must be digits (PAN)".into());
    }
    // Character 12: uppercase letter (PAN)
    if !bytes[11].is_ascii_uppercase() {
        return Err("Character 12 of GSTIN must be an uppercase letter".into());
    }
    // Character 13: entity number (alphanumeric)
    if !bytes[12].is_ascii_alphanumeric() {
        return Err("Character 13 of GSTIN must be alphanumeric".into());
    }
    // Character 14: Z
    if bytes[13] != b'Z' {
        return Err("Character 14 of GSTIN must be 'Z'".into());
    }
    // Character 15: checksum alphanumeric
    if !bytes[14].is_ascii_alphanumeric() {
        return Err("Character 15 of GSTIN must be alphanumeric checksum".into());
    }
    Ok(())
}

pub fn is_inter_state(company_state_code: &str, place_of_supply_code: &str) -> bool {
    let c = company_state_code.trim();
    let p = place_of_supply_code.trim();
    !c.is_empty() && !p.is_empty() && c != p
}

/// Returns true if the 2-digit GST state code is a Union Territory (CGST + UTGST applies intra-UT).
#[allow(dead_code)]
pub fn is_intra_ut(state_code: &str) -> bool {
    matches!(state_code.trim(), "04" | "26" | "31" | "35" | "38")
}

/// Reverse-calculates `(pre_tax_amount, total_gst_amount)` from a GST-inclusive amount.
/// Matches `inclusive * 100 / (100 + gst_rate)` rounded to 2 decimal places.
pub fn split_inclusive_gst(inclusive_amount: f64, gst_rate: f64) -> (f64, f64) {
    if gst_rate <= 0.0 || inclusive_amount <= 0.0 {
        return (round2(inclusive_amount.max(0.0)), 0.0);
    }
    let taxable = round2(inclusive_amount * 100.0 / (100.0 + gst_rate));
    let tax = round2(inclusive_amount - taxable);
    (taxable, tax)
}

/// Validates PAN 4th-character constitution rule (Module 14.2: 'P' requires Proprietorship/Individual).
#[allow(dead_code)]
pub fn validate_pan_constitution(pan: &str, constitution: &str) -> Result<(), String> {
    let p = pan.trim().to_uppercase();
    if p.len() != 10 {
        return Err("PAN must be 10 characters".into());
    }
    let ch4 = p.as_bytes()[3] as char;
    let c = constitution.trim().to_lowercase();
    if ch4 == 'P' && !(c.contains("proprietor") || c.contains("individual")) {
        return Err("PAN 4th character 'P' requires Constitution of Business = Proprietorship".into());
    }
    if ch4 == 'C' && !c.contains("company") {
        return Err("PAN 4th character 'C' requires Constitution of Business = Company".into());
    }
    if ch4 == 'F' && !(c.contains("firm") || c.contains("partnership") || c.contains("llp")) {
        return Err("PAN 4th character 'F' requires Constitution of Business = Partnership / LLP".into());
    }
    Ok(())
}

pub fn compute_line_gst(
    qty: f64,
    rate: f64,
    discount_pct: f64,
    gst_rate: f64,
    cess_rate: f64,
    inter_state: bool,
    gst_enabled: bool,
) -> (f64, f64, f64, f64, f64, f64) {
    let gross = (qty * rate).max(0.0);
    let disc = gross * (discount_pct.clamp(0.0, 100.0) / 100.0);
    let taxable = round2(gross - disc);
    if !gst_enabled || gst_rate <= 0.0 {
        return (taxable, 0.0, 0.0, 0.0, 0.0, taxable);
    }
    let total_gst = round2(taxable * gst_rate / 100.0);
    let (cgst, sgst, igst) = if inter_state {
        (0.0, 0.0, total_gst)
    } else {
        let half = round2(total_gst / 2.0);
        (half, round2(total_gst - half), 0.0)
    };
    let cess = round2(taxable * cess_rate / 100.0);
    let total = round2(taxable + cgst + sgst + igst + cess);
    (taxable, cgst, sgst, igst, cess, total)
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsnSummaryRow {
    pub hsn_sac: String,
    pub uqc: String,
    pub total_qty: f64,
    pub taxable_value: f64,
    pub gst_rate: f64,
    pub cgst: f64,
    pub sgst: f64,
    pub igst: f64,
    pub cess: f64,
    pub total_tax: f64,
}

pub fn build_hsn_summary(voucher: &Voucher) -> Vec<HsnSummaryRow> {
    let mut map: BTreeMap<(String, String), HsnSummaryRow> = BTreeMap::new();
    for line in &voucher.items {
        let key = (line.hsn_sac.clone(), format!("{:.1}", line.gst_rate));
        let entry = map.entry(key).or_insert_with(|| HsnSummaryRow {
            hsn_sac: if line.hsn_sac.is_empty() {
                "9999".to_string()
            } else {
                line.hsn_sac.clone()
            },
            uqc: line.unit.clone(),
            total_qty: 0.0,
            taxable_value: 0.0,
            gst_rate: line.gst_rate,
            cgst: 0.0,
            sgst: 0.0,
            igst: 0.0,
            cess: 0.0,
            total_tax: 0.0,
        });
        entry.total_qty += line.qty;
        entry.taxable_value = round2(entry.taxable_value + line.taxable_value);
        entry.cgst = round2(entry.cgst + line.cgst);
        entry.sgst = round2(entry.sgst + line.sgst);
        entry.igst = round2(entry.igst + line.igst);
        entry.cess = round2(entry.cess + line.cess);
        entry.total_tax = round2(entry.cgst + entry.sgst + entry.igst + entry.cess);
    }
    map.into_values().collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gstr1Summary {
    pub gstin: String,
    pub fp: String,
    pub b2b_count: usize,
    pub b2b_taxable: f64,
    pub b2b_tax: f64,
    pub b2cl_count: usize,
    pub b2cl_taxable: f64,
    pub b2cl_tax: f64,
    pub b2cs_count: usize,
    pub b2cs_taxable: f64,
    pub b2cs_tax: f64,
    pub cdnr_count: usize,
    pub cdnr_taxable: f64,
    pub cdnr_tax: f64,
    pub hsn_rows: Vec<HsnSummaryRow>,
    pub incomplete_vouchers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gstr3bSummary {
    pub outward_taxable: f64,
    pub outward_igst: f64,
    pub outward_cgst: f64,
    pub outward_sgst: f64,
    pub outward_cess: f64,
    pub itc_igst: f64,
    pub itc_cgst: f64,
    pub itc_sgst: f64,
    pub itc_cess: f64,
    pub net_payable_igst: f64,
    pub net_payable_cgst: f64,
    pub net_payable_sgst: f64,
    pub net_payable_cess: f64,
}

pub fn compute_gstr1(company: &Company, period_prefix: &str) -> Gstr1Summary {
    let mut s = Gstr1Summary {
        gstin: company.features.gstin.clone(),
        fp: period_prefix.to_string(),
        b2b_count: 0,
        b2b_taxable: 0.0,
        b2b_tax: 0.0,
        b2cl_count: 0,
        b2cl_taxable: 0.0,
        b2cl_tax: 0.0,
        b2cs_count: 0,
        b2cs_taxable: 0.0,
        b2cs_tax: 0.0,
        cdnr_count: 0,
        cdnr_taxable: 0.0,
        cdnr_tax: 0.0,
        hsn_rows: Vec::new(),
        incomplete_vouchers: Vec::new(),
    };
    let mut hsn_map: BTreeMap<(String, String), HsnSummaryRow> = BTreeMap::new();

    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_post_dated {
            continue;
        }
        if !period_prefix.is_empty() && !v.date.starts_with(period_prefix) {
            continue;
        }
        if !matches!(v.voucher_type, VoucherType::Sales | VoucherType::CreditNote) {
            continue;
        }
        let party = company.ledgers.iter().find(|l| l.id == v.party_ledger_id);
        let party_gstin = party.map(|l| l.gstin.as_str()).unwrap_or("");
        let tax = round2(v.total_cgst + v.total_sgst + v.total_igst + v.total_cess);

        if !party_gstin.is_empty() {
            if let Err(e) = validate_gstin(party_gstin) {
                s.incomplete_vouchers.push(format!("{}: {}", v.voucher_number, e));
            }
        }
        if v.items.iter().any(|i| i.hsn_sac.trim().is_empty()) {
            s.incomplete_vouchers
                .push(format!("{}: Missing HSN/SAC on item", v.voucher_number));
        }

        if v.voucher_type == VoucherType::CreditNote {
            s.cdnr_count += 1;
            s.cdnr_taxable = round2(s.cdnr_taxable + v.total_taxable);
            s.cdnr_tax = round2(s.cdnr_tax + tax);
        } else if !party_gstin.trim().is_empty() {
            s.b2b_count += 1;
            s.b2b_taxable = round2(s.b2b_taxable + v.total_taxable);
            s.b2b_tax = round2(s.b2b_tax + tax);
        } else if is_inter_state(&company.state_code, &v.place_of_supply_code) && v.grand_total > 250_000.0 {
            s.b2cl_count += 1;
            s.b2cl_taxable = round2(s.b2cl_taxable + v.total_taxable);
            s.b2cl_tax = round2(s.b2cl_tax + tax);
        } else {
            s.b2cs_count += 1;
            s.b2cs_taxable = round2(s.b2cs_taxable + v.total_taxable);
            s.b2cs_tax = round2(s.b2cs_tax + tax);
        }

        for row in build_hsn_summary(v) {
            let key = (row.hsn_sac.clone(), format!("{:.1}", row.gst_rate));
            let entry = hsn_map.entry(key).or_insert_with(|| HsnSummaryRow {
                hsn_sac: row.hsn_sac,
                uqc: row.uqc,
                total_qty: 0.0,
                taxable_value: 0.0,
                gst_rate: row.gst_rate,
                cgst: 0.0,
                sgst: 0.0,
                igst: 0.0,
                cess: 0.0,
                total_tax: 0.0,
            });
            entry.total_qty += row.total_qty;
            entry.taxable_value = round2(entry.taxable_value + row.taxable_value);
            entry.cgst = round2(entry.cgst + row.cgst);
            entry.sgst = round2(entry.sgst + row.sgst);
            entry.igst = round2(entry.igst + row.igst);
            entry.cess = round2(entry.cess + row.cess);
            entry.total_tax = round2(entry.total_tax + row.total_tax);
        }
    }
    s.hsn_rows = hsn_map.into_values().collect();
    s
}

pub fn compute_gstr3b(company: &Company, period_prefix: &str) -> Gstr3bSummary {
    let mut s = Gstr3bSummary {
        outward_taxable: 0.0,
        outward_igst: 0.0,
        outward_cgst: 0.0,
        outward_sgst: 0.0,
        outward_cess: 0.0,
        itc_igst: 0.0,
        itc_cgst: 0.0,
        itc_sgst: 0.0,
        itc_cess: 0.0,
        net_payable_igst: 0.0,
        net_payable_cgst: 0.0,
        net_payable_sgst: 0.0,
        net_payable_cess: 0.0,
    };

    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_post_dated {
            continue;
        }
        if !period_prefix.is_empty() && !v.date.starts_with(period_prefix) {
            continue;
        }
        match v.voucher_type {
            VoucherType::Sales => {
                s.outward_taxable = round2(s.outward_taxable + v.total_taxable);
                s.outward_igst = round2(s.outward_igst + v.total_igst);
                s.outward_cgst = round2(s.outward_cgst + v.total_cgst);
                s.outward_sgst = round2(s.outward_sgst + v.total_sgst);
                s.outward_cess = round2(s.outward_cess + v.total_cess);
            }
            VoucherType::CreditNote => {
                s.outward_taxable = round2(s.outward_taxable - v.total_taxable);
                s.outward_igst = round2(s.outward_igst - v.total_igst);
                s.outward_cgst = round2(s.outward_cgst - v.total_cgst);
                s.outward_sgst = round2(s.outward_sgst - v.total_sgst);
                s.outward_cess = round2(s.outward_cess - v.total_cess);
            }
            VoucherType::Purchase => {
                if company.features.gst_registration_type != GstRegistrationType::Composition {
                    s.itc_igst = round2(s.itc_igst + v.total_igst);
                    s.itc_cgst = round2(s.itc_cgst + v.total_cgst);
                    s.itc_sgst = round2(s.itc_sgst + v.total_sgst);
                    s.itc_cess = round2(s.itc_cess + v.total_cess);
                }
            }
            VoucherType::DebitNote => {
                if company.features.gst_registration_type != GstRegistrationType::Composition {
                    s.itc_igst = round2(s.itc_igst - v.total_igst);
                    s.itc_cgst = round2(s.itc_cgst - v.total_cgst);
                    s.itc_sgst = round2(s.itc_sgst - v.total_sgst);
                    s.itc_cess = round2(s.itc_cess - v.total_cess);
                }
            }
            _ => {}
        }
    }

    s.net_payable_igst = round2((s.outward_igst - s.itc_igst).max(0.0));
    s.net_payable_cgst = round2((s.outward_cgst - s.itc_cgst).max(0.0));
    s.net_payable_sgst = round2((s.outward_sgst - s.itc_sgst).max(0.0));
    s.net_payable_cess = round2((s.outward_cess - s.itc_cess).max(0.0));
    s
}

pub fn generate_mock_irn(company_gstin: &str, voucher_number: &str, date: &str) -> (String, String) {
    let seed = format!("{}|{}|{}", company_gstin, voucher_number, date);
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in seed.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let irn = format!("{:016x}{:016x}{:016x}{:016x}", hash, hash.rotate_left(13), hash.rotate_right(7), hash ^ 0x55aa55aa55aa55aa);
    let ack = format!("1126{:011}", hash % 100_000_000_000);
    (irn, ack)
}

pub fn amount_in_indian_words(amount: f64, currency_name: &str, sub_unit: &str) -> String {
    let total_paise = (amount.abs() * 100.0).round() as u64;
    let rupees = total_paise / 100;
    let paise = total_paise % 100;
    let mut parts = Vec::new();
    if rupees == 0 {
        parts.push("Zero".to_string());
    } else {
        parts.push(indian_number_words(rupees));
    }
    let cur = if currency_name.eq_ignore_ascii_case("INR") {
        "Rupees"
    } else {
        currency_name
    };
    if paise > 0 {
        format!("{} {} and {} {} Only", cur, parts.join(" "), indian_number_words(paise), sub_unit)
    } else {
        format!("{} {} Only", cur, parts.join(" "))
    }
}

fn indian_number_words(mut n: u64) -> String {
    if n == 0 {
        return "Zero".to_string();
    }
    let mut out = Vec::new();
    let crores = n / 10_000_000;
    n %= 10_000_000;
    let lakhs = n / 100_000;
    n %= 100_000;
    let thousands = n / 1_000;
    n %= 1_000;
    let hundreds = n / 100;
    let rem = n % 100;

    if crores > 0 {
        out.push(format!("{} Crore", indian_number_words(crores)));
    }
    if lakhs > 0 {
        out.push(format!("{} Lakh", two_digit_words(lakhs)));
    }
    if thousands > 0 {
        out.push(format!("{} Thousand", two_digit_words(thousands)));
    }
    if hundreds > 0 {
        out.push(format!("{} Hundred", two_digit_words(hundreds)));
    }
    if rem > 0 {
        out.push(two_digit_words(rem));
    }
    out.join(" ")
}

fn two_digit_words(n: u64) -> String {
    const ONES: &[&str] = &[
        "", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
        "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen", "Seventeen", "Eighteen", "Nineteen",
    ];
    const TENS: &[&str] = &[
        "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
    ];
    if n < 20 {
        ONES[n as usize].to_string()
    } else {
        let t = TENS[(n / 10) as usize];
        let o = ONES[(n % 10) as usize];
        if o.is_empty() {
            t.to_string()
        } else {
            format!("{} {}", t, o)
        }
    }
}
