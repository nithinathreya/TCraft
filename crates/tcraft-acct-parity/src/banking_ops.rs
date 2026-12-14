use crate::sanitize_csv_cell;
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentLimitDecision {
    Approved,
    ExceedsSingleLimit { amount: Decimal, limit: Decimal },
    ExceedsDailyLimit { projected_daily: Decimal, limit: Decimal },
}

/// Single & cumulative daily transaction limit guard for connected banking payments.
pub fn validate_bank_payment_limit(
    tx_amount: Decimal,
    today_disbursed: Decimal,
    single_limit: Decimal,
    daily_limit: Decimal,
) -> PaymentLimitDecision {
    if single_limit > Decimal::ZERO && tx_amount > single_limit {
        return PaymentLimitDecision::ExceedsSingleLimit {
            amount: tx_amount,
            limit: single_limit,
        };
    }
    let projected = today_disbursed + tx_amount;
    if daily_limit > Decimal::ZERO && projected > daily_limit {
        return PaymentLimitDecision::ExceedsDailyLimit {
            projected_daily: projected,
            limit: daily_limit,
        };
    }
    PaymentLimitDecision::Approved
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankBatchFormat {
    Hdfc,
    Icici,
    Sbi,
    Axis,
    GenericNeft,
}

impl BankBatchFormat {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Hdfc => "HDFC",
            Self::Icici => "ICICI",
            Self::Sbi => "SBI",
            Self::Axis => "AXIS",
            Self::GenericNeft => "GENERIC_NEFT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BankPaymentRow {
    pub beneficiary_name: String,
    pub account_no: String,
    pub ifsc: String,
    pub amount: Decimal,
    pub narration: String,
}

pub fn format_bank_epayment_batch(fmt: BankBatchFormat, rows: &[BankPaymentRow]) -> String {
    let mut out = String::from("BankFormat,Beneficiary,AccountNo,IFSC,Amount,Narration\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            fmt.code(),
            sanitize_csv_cell(&r.beneficiary_name),
            sanitize_csv_cell(&r.account_no),
            sanitize_csv_cell(&r.ifsc),
            r.amount.round_dp(2),
            sanitize_csv_cell(&r.narration),
        ));
    }
    out
}

#[derive(Debug, Clone)]
pub struct PdcEntry {
    pub cheque_no: String,
    pub is_receipt: bool,
    pub amount: Decimal,
}

pub fn summarize_pdc(entries: &[PdcEntry]) -> (Decimal, Decimal) {
    let mut rx = Decimal::ZERO;
    let mut pay = Decimal::ZERO;
    for e in entries {
        if e.is_receipt {
            rx += e.amount;
        } else {
            pay += e.amount;
        }
    }
    (rx.round_dp(2), pay.round_dp(2))
}

#[derive(Debug, Clone)]
pub struct ConnectedBankSpec {
    pub code: &'static str,
    pub name: &'static str,
    pub ifsc_prefix: &'static str,
    pub format: BankBatchFormat,
    pub supports_mt940: bool,
    pub supports_ofx: bool,
    pub supports_reverse_file: bool,
}

macro_rules! bank {
    ($code:expr, $name:expr, $ifsc:expr, $fmt:expr) => {
        ConnectedBankSpec {
            code: $code,
            name: $name,
            ifsc_prefix: $ifsc,
            format: $fmt,
            supports_mt940: true,
            supports_ofx: true,
            supports_reverse_file: true,
        }
    };
}

/// Directory of 150 connected Indian & global banks (PSB, Private, SFB, Payments, Foreign, Coop & RRB).
pub fn connected_banks_directory() -> &'static [ConnectedBankSpec] {
    use BankBatchFormat as F;
    &[
        // Top Private & Public Sector Banks
        bank!("HDFC", "HDFC Bank", "HDFC", F::Hdfc),
        bank!("ICIC", "ICICI Bank", "ICIC", F::Icici),
        bank!("SBIN", "State Bank of India", "SBIN", F::Sbi),
        bank!("UTIB", "Axis Bank", "UTIB", F::Axis),
        bank!("KKBK", "Kotak Mahindra Bank", "KKBK", F::GenericNeft),
        bank!("PUNB", "Punjab National Bank", "PUNB", F::GenericNeft),
        bank!("BARB", "Bank of Baroda", "BARB", F::GenericNeft),
        bank!("CNRB", "Canara Bank", "CNRB", F::GenericNeft),
        bank!("UBIN", "Union Bank of India", "UBIN", F::GenericNeft),
        bank!("IDIB", "Indian Bank", "IDIB", F::GenericNeft),
        bank!("BKID", "Bank of India", "BKID", F::GenericNeft),
        bank!("CBIN", "Central Bank of India", "CBIN", F::GenericNeft),
        bank!("IOBA", "Indian Overseas Bank", "IOBA", F::GenericNeft),
        bank!("UCBA", "UCO Bank", "UCBA", F::GenericNeft),
        bank!("MAHB", "Bank of Maharashtra", "MAHB", F::GenericNeft),
        bank!("PSIB", "Punjab & Sind Bank", "PSIB", F::GenericNeft),
        bank!("INDB", "IndusInd Bank", "INDB", F::GenericNeft),
        bank!("YESB", "Yes Bank", "YESB", F::GenericNeft),
        bank!("IDFB", "IDFC FIRST Bank", "IDFB", F::GenericNeft),
        bank!("FDRL", "Federal Bank", "FDRL", F::GenericNeft),
        bank!("RATN", "RBL Bank", "RATN", F::GenericNeft),
        bank!("BDBL", "Bandhan Bank", "BDBL", F::GenericNeft),
        bank!("SIBL", "South Indian Bank", "SIBL", F::GenericNeft),
        bank!("KVBL", "Karur Vysya Bank", "KVBL", F::GenericNeft),
        bank!("CIUB", "City Union Bank", "CIUB", F::GenericNeft),
        bank!("CSBK", "CSB Bank", "CSBK", F::GenericNeft),
        bank!("DCBL", "DCB Bank", "DCBL", F::GenericNeft),
        bank!("KARB", "Karnataka Bank", "KARB", F::GenericNeft),
        bank!("TMBL", "Tamilnad Mercantile Bank", "TMBL", F::GenericNeft),
        bank!("JAKA", "Jammu & Kashmir Bank", "JAKA", F::GenericNeft),
        bank!("DLXB", "Dhanlaxmi Bank", "DLXB", F::GenericNeft),
        bank!("NTBL", "Nainital Bank", "NTBL", F::GenericNeft),
        // Small Finance Banks
        bank!("AUBL", "AU Small Finance Bank", "AUBL", F::GenericNeft),
        bank!("ESFB", "Equitas Small Finance Bank", "ESFB", F::GenericNeft),
        bank!("UJVN", "Ujjivan Small Finance Bank", "UJVN", F::GenericNeft),
        bank!("JSFB", "Jana Small Finance Bank", "JSFB", F::GenericNeft),
        bank!("SURY", "Suryoday Small Finance Bank", "SURY", F::GenericNeft),
        bank!("FSFB", "Fincare Small Finance Bank", "FSFB", F::GenericNeft),
        bank!("UTKS", "Utkarsh Small Finance Bank", "UTKS", F::GenericNeft),
        bank!("ESAF", "ESAF Small Finance Bank", "ESAF", F::GenericNeft),
        bank!("CLBL", "Capital Small Finance Bank", "CLBL", F::GenericNeft),
        bank!("NESF", "North East Small Finance Bank", "NESF", F::GenericNeft),
        bank!("UNBA", "Unity Small Finance Bank", "UNBA", F::GenericNeft),
        bank!("SMCB", "Shivalik Small Finance Bank", "SMCB", F::GenericNeft),
        // Payments Banks
        bank!("AIRP", "Airtel Payments Bank", "AIRP", F::GenericNeft),
        bank!("IPOS", "India Post Payments Bank", "IPOS", F::GenericNeft),
        bank!("JIOP", "Jio Payments Bank", "JIOP", F::GenericNeft),
        bank!("FINO", "Fino Payments Bank", "FINO", F::GenericNeft),
        bank!("PYTM", "Paytm Payments Bank", "PYTM", F::GenericNeft),
        bank!("NSPB", "NSDL Payments Bank", "NSPB", F::GenericNeft),
        // Major Urban Cooperative Banks
        bank!("SRCB", "Saraswat Co-operative Bank", "SRCB", F::GenericNeft),
        bank!("COSB", "Cosmos Co-operative Bank", "COSB", F::GenericNeft),
        bank!("SVCB", "SVC Co-operative Bank", "SVCB", F::GenericNeft),
        bank!("ABHY", "Abhyudaya Co-operative Bank", "ABHY", F::GenericNeft),
        bank!("NKGS", "NKGSB Co-operative Bank", "NKGS", F::GenericNeft),
        bank!("TJSB", "TJSB Sahakari Bank", "TJSB", F::GenericNeft),
        bank!("BNSB", "Bassein Catholic Co-op Bank", "BNSB", F::GenericNeft),
        bank!("KJSB", "Kalyan Janata Sahakari Bank", "KJSB", F::GenericNeft),
        bank!("JSBP", "Janata Sahakari Bank Pune", "JSBP", F::GenericNeft),
        bank!("DNSB", "Dombivli Nagari Sahakari Bank", "DNSB", F::GenericNeft),
        bank!("GSCB", "Gujarat State Co-op Bank", "GSCB", F::GenericNeft),
        bank!("MSCI", "Maharashtra State Co-op Bank", "MSCI", F::GenericNeft),
        bank!("APBL", "Andhra Pradesh State Co-op Bank", "APBL", F::GenericNeft),
        bank!("TSAB", "Telangana State Co-op Apex Bank", "TSAB", F::GenericNeft),
        bank!("TNSC", "Tamil Nadu State Apex Co-op Bank", "TNSC", F::GenericNeft),
        bank!("KSCB", "Karnataka State Co-op Apex Bank", "KSCB", F::GenericNeft),
        bank!("KLCB", "Kerala State Co-op Bank", "KLCB", F::GenericNeft),
        bank!("WBSC", "West Bengal State Co-op Bank", "WBSC", F::GenericNeft),
        bank!("RGCB", "Rajasthan State Co-op Bank", "RGCB", F::GenericNeft),
        bank!("ORCB", "Odisha State Co-op Bank", "ORCB", F::GenericNeft),
        bank!("MPSE", "MP Rajya Sahakari Bank", "MPSE", F::GenericNeft),
        bank!("UTCO", "UP Co-operative Bank", "UTCO", F::GenericNeft),
        bank!("HARC", "Haryana State Co-op Apex Bank", "HARC", F::GenericNeft),
        bank!("PJSB", "Punjab State Co-op Bank", "PJSB", F::GenericNeft),
        bank!("HPSC", "HP State Co-op Bank", "HPSC", F::GenericNeft),
        bank!("UKCB", "Uttarakhand State Co-op Bank", "UKCB", F::GenericNeft),
        bank!("ASCB", "Assam Co-operative Apex Bank", "ASCB", F::GenericNeft),
        bank!("BRCB", "Bihar State Co-op Bank", "BRCB", F::GenericNeft),
        bank!("JHCB", "Jharkhand State Co-op Bank", "JHCB", F::GenericNeft),
        bank!("CGSC", "Chhattisgarh Rajya Sahakari Bank", "CGSC", F::GenericNeft),
        bank!("GOCB", "Goa State Co-op Bank", "GOCB", F::GenericNeft),
        bank!("SKSB", "Sikkim State Co-op Bank", "SKSB", F::GenericNeft),
        bank!("TRCB", "Tripura State Co-op Bank", "TRCB", F::GenericNeft),
        bank!("MGCB", "Meghalaya Co-op Apex Bank", "MGCB", F::GenericNeft),
        bank!("MNCB", "Manipur State Co-op Bank", "MNCB", F::GenericNeft),
        bank!("NACB", "Nagaland State Co-op Bank", "NACB", F::GenericNeft),
        bank!("MZCB", "Mizoram Co-op Apex Bank", "MZCB", F::GenericNeft),
        bank!("APAC", "Arunachal Pradesh State Co-op Bank", "APAC", F::GenericNeft),
        bank!("ADCC", "Ahmedabad District Co-op Bank", "ADCC", F::GenericNeft),
        bank!("SDCB", "Surat District Co-op Bank", "SDCB", F::GenericNeft),
        bank!("RDCB", "Rajkot District Co-op Bank", "RDCB", F::GenericNeft),
        bank!("VDCB", "Baroda Central Co-op Bank", "VDCB", F::GenericNeft),
        bank!("MDCC", "Mumbai District Central Co-op Bank", "MDCC", F::GenericNeft),
        bank!("PDCC", "Pune District Central Co-op Bank", "PDCC", F::GenericNeft),
        bank!("KLDB", "Kalupur Commercial Co-op Bank", "KCCB", F::GenericNeft),
        bank!("MCBL", "Mahanagar Co-op Bank", "MCBL", F::GenericNeft),
        bank!("AMCB", "Ahmedabad Mercantile Co-op Bank", "AMCB", F::GenericNeft),
        bank!("GSBL", "Greater Bombay Co-op Bank", "GBCB", F::GenericNeft),
        bank!("ZCCB", "Zoroastrian Co-op Bank", "ZCCB", F::GenericNeft),
        bank!("CCBL", "Citizen Credit Co-op Bank", "CCBL", F::GenericNeft),
        // Regional Rural Banks
        bank!("BGVB", "Bangiya Gramin Vikash Bank", "BGVB", F::GenericNeft),
        bank!("BUPB", "Baroda UP Bank", "BUPB", F::GenericNeft),
        bank!("BRGB", "Baroda Rajasthan Kshetriya Gramin Bank", "BRGB", F::GenericNeft),
        bank!("BGGB", "Baroda Gujarat Gramin Bank", "BGGB", F::GenericNeft),
        bank!("KGBV", "Karnataka Gramin Bank", "PKGB", F::GenericNeft),
        bank!("KVGB", "Karnataka Vikas Grameena Bank", "KVGB", F::GenericNeft),
        bank!("KLGB", "Kerala Gramin Bank", "KLGB", F::GenericNeft),
        bank!("TGBV", "Telangana Grameena Bank", "TGBV", F::GenericNeft),
        bank!("APGV", "Andhra Pragathi Grameena Bank", "APGV", F::GenericNeft),
        bank!("APGB", "Andhra Pradesh Grameena Vikas Bank", "APGB", F::GenericNeft),
        bank!("TNGB", "Tamil Nadu Grama Bank", "TNGB", F::GenericNeft),
        bank!("MPGB", "Madhya Pradesh Gramin Bank", "MPGB", F::GenericNeft),
        bank!("CRGB", "Chhattisgarh Rajya Gramin Bank", "CRGB", F::GenericNeft),
        bank!("RMGB", "Rajasthan Marudhara Gramin Bank", "RMGB", F::GenericNeft),
        bank!("SHGB", "Sarva Haryana Gramin Bank", "SHGB", F::GenericNeft),
        bank!("PUGB", "Punjab Gramin Bank", "PUGB", F::GenericNeft),
        bank!("HPGB", "Himachal Pradesh Gramin Bank", "HPGB", F::GenericNeft),
        bank!("UGB1", "Uttarakhand Gramin Bank", "UTGB", F::GenericNeft),
        bank!("AGVB", "Assam Gramin Vikash Bank", "AGVB", F::GenericNeft),
        bank!("JRGB", "Jharkhand Rajya Gramin Bank", "JRGB", F::GenericNeft),
        bank!("DBGB", "Dakshin Bihar Gramin Bank", "DBGB", F::GenericNeft),
        bank!("UBGB", "Uttar Bihar Gramin Bank", "UBGB", F::GenericNeft),
        bank!("OGB1", "Odisha Gramya Bank", "ODGB", F::GenericNeft),
        bank!("MGB1", "Maharashtra Gramin Bank", "MAHG", F::GenericNeft),
        bank!("VKGB", "Vidharbha Konkan Gramin Bank", "BKID", F::GenericNeft),
        bank!("AGB1", "Aryavart Bank", "ARYA", F::GenericNeft),
        bank!("PPGB", "Prathama UP Gramin Bank", "PUGB", F::GenericNeft),
        bank!("SGB1", "Saurashtra Gramin Bank", "SGBA", F::GenericNeft),
        bank!("TGB1", "Tripura Gramin Bank", "TGRB", F::GenericNeft),
        bank!("MZG1", "Mizoram Rural Bank", "MZRB", F::GenericNeft),
        // Foreign & Global Banks Operating in India
        bank!("HSBC", "HSBC Bank India", "HSBC", F::GenericNeft),
        bank!("CITI", "Citibank N.A.", "CITI", F::GenericNeft),
        bank!("SCBL", "Standard Chartered Bank", "SCBL", F::GenericNeft),
        bank!("DEUT", "Deutsche Bank", "DEUT", F::GenericNeft),
        bank!("DBSS", "DBS Bank India", "DBSS", F::GenericNeft),
        bank!("BARC", "Barclays Bank", "BARC", F::GenericNeft),
        bank!("BOFA", "Bank of America", "BOFA", F::GenericNeft),
        bank!("CHAS", "JPMorgan Chase Bank", "CHAS", F::GenericNeft),
        bank!("BNPA", "BNP Paribas", "BNPA", F::GenericNeft),
        bank!("SOGE", "Societe Generale", "SOGE", F::GenericNeft),
        bank!("BOTK", "MUFG Bank", "BOTK", F::GenericNeft),
        bank!("MHCB", "Mizuho Bank", "MHCB", F::GenericNeft),
        bank!("SMBC", "Sumitomo Mitsui Banking Corp", "SMBC", F::GenericNeft),
        bank!("CRLY", "Credit Agricole CIB", "CRLY", F::GenericNeft),
        bank!("RABO", "Rabobank International", "RABO", F::GenericNeft),
        bank!("NBAD", "First Abu Dhabi Bank", "NBAD", F::GenericNeft),
        bank!("EBIL", "Emirates NBD", "EBIL", F::GenericNeft),
        bank!("QNBA", "Qatar National Bank", "QNBA", F::GenericNeft),
        bank!("MSHQ", "Mashreq Bank", "MSHQ", F::GenericNeft),
        bank!("ANZB", "ANZ Banking Group", "ANZB", F::GenericNeft),
        bank!("ICBK", "ICBC India", "ICBK", F::GenericNeft),
        bank!("BKCH", "Bank of China", "BKCH", F::GenericNeft),
        bank!("SHBK", "Shinhan Bank", "SHBK", F::GenericNeft),
        bank!("HVBK", "Woori Bank", "HVBK", F::GenericNeft),
        bank!("KOEX", "KEB Hana Bank", "KOEX", F::GenericNeft),
        bank!("ABNA", "ABN AMRO Bank", "ABNA", F::GenericNeft),
        bank!("BKNS", "Bank of Nova Scotia", "NOSC", F::GenericNeft),
        bank!("BCTI", "CTBC Bank", "CTCB", F::GenericNeft),
        bank!("BSBA", "Bank of Ceylon", "BCEY", F::GenericNeft),
        bank!("DOHA", "Doha Bank", "DOHB", F::GenericNeft),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversePaymentStatus {
    Processed,
    Pending,
    Rejected,
}

impl ReversePaymentStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Processed => "Processed",
            Self::Pending => "Pending",
            Self::Rejected => "Rejected",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PaymentReverseRow {
    pub batch_ref: String,
    pub beneficiary: String,
    pub account_no: String,
    pub amount: Decimal,
    pub utr: String,
    pub status: ReversePaymentStatus,
    pub reason: String,
}

/// Parses bank Payment Reverse File CSV (`BatchRef,Beneficiary,AccountNo,Amount,UTR,Status,Reason`).
pub fn parse_payment_reverse_file(csv: &str) -> Vec<PaymentReverseRow> {
    use std::str::FromStr;
    let mut out = Vec::new();
    for line in csv.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .split(',')
            .map(|c| c.trim().trim_matches('"'))
            .collect();
        if cols.len() < 6 {
            continue;
        }
        let first_lo = cols[0].to_ascii_lowercase();
        if first_lo == "batchref" || first_lo == "batch_ref" || first_lo == "batch ref" {
            continue;
        }
        let amount = Decimal::from_str(&cols[3].replace(',', "")).unwrap_or(Decimal::ZERO);
        let status_up = cols[5].to_ascii_uppercase();
        let status = if status_up.contains("SUCC")
            || status_up.contains("PROC")
            || status_up.contains("PAID")
            || status_up.contains("EXEC")
        {
            ReversePaymentStatus::Processed
        } else if status_up.contains("REJ")
            || status_up.contains("FAIL")
            || status_up.contains("BOUNC")
            || status_up.contains("RET")
        {
            ReversePaymentStatus::Rejected
        } else {
            ReversePaymentStatus::Pending
        };
        out.push(PaymentReverseRow {
            batch_ref: cols[0].to_string(),
            beneficiary: cols[1].to_string(),
            account_no: cols[2].to_string(),
            amount: amount.round_dp(2),
            utr: cols[4].to_string(),
            status,
            reason: cols.get(6).copied().unwrap_or("").to_string(),
        });
    }
    out
}

#[derive(Debug, Clone)]
pub struct BankStatementLine {
    pub date: String,
    pub amount: Decimal,
    pub is_credit: bool,
    pub reference: String,
    pub narration: String,
}

/// Parses SWIFT MT940 `:61:` transaction lines and `:86:` narration lines.
pub fn parse_mt940(input: &str) -> Vec<BankStatementLine> {
    use std::str::FromStr;
    let mut out: Vec<BankStatementLine> = Vec::new();
    for raw in input.lines() {
        let line = raw.trim();
        if let Some(rest) = line.strip_prefix(":61:") {
            if rest.len() < 10 {
                continue;
            }
            let yy = &rest[0..2];
            let mm = &rest[2..4];
            let dd = &rest[4..6];
            let date = format!("20{yy}-{mm}-{dd}");
            let tail = &rest[6..];
            // Skip optional 4-digit entry date (MMDD)
            let tail = if tail.len() >= 4 && tail[..4].bytes().all(|b| b.is_ascii_digit()) {
                &tail[4..]
            } else {
                tail
            };
            let (is_credit, after_dc) = if let Some(s) = tail.strip_prefix("RC") {
                (false, s)
            } else if let Some(s) = tail.strip_prefix("RD") {
                (true, s)
            } else if let Some(s) = tail.strip_prefix('C') {
                (true, s)
            } else if let Some(s) = tail.strip_prefix('D') {
                (false, s)
            } else {
                continue;
            };
            let amt_end = after_dc
                .find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
                .unwrap_or(after_dc.len());
            let amt_str = after_dc[..amt_end].replace(',', ".");
            let amount = Decimal::from_str(&amt_str).unwrap_or(Decimal::ZERO).round_dp(2);
            let reference = after_dc
                .split("//")
                .nth(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| after_dc[amt_end..].trim().to_string());
            out.push(BankStatementLine {
                date,
                amount,
                is_credit,
                reference,
                narration: String::new(),
            });
        } else if let Some(narr) = line.strip_prefix(":86:") {
            if let Some(last) = out.last_mut() {
                if last.narration.is_empty() {
                    last.narration = narr.trim().to_string();
                } else {
                    last.narration.push(' ');
                    last.narration.push_str(narr.trim());
                }
            }
        }
    }
    out
}

/// Parses OFX/QFX `<STMTTRN>` transaction blocks.
pub fn parse_ofx(input: &str) -> Vec<BankStatementLine> {
    use std::str::FromStr;
    fn tag_val<'a>(block: &'a str, tag: &str) -> Option<&'a str> {
        let marker = format!("<{tag}>");
        let start = block.find(&marker)? + marker.len();
        let rest = &block[start..];
        let end = rest.find(['<', '\r', '\n']).unwrap_or(rest.len());
        Some(rest[..end].trim())
    }
    let mut out = Vec::new();
    let mut cursor = input;
    while let Some(pos) = cursor.find("<STMTTRN>") {
        let after = &cursor[pos + "<STMTTRN>".len()..];
        let end = after.find("</STMTTRN>").unwrap_or(after.len());
        let block = &after[..end];
        let dt_raw = tag_val(block, "DTPOSTED").unwrap_or("");
        let date = if dt_raw.len() >= 8 {
            format!("{}-{}-{}", &dt_raw[0..4], &dt_raw[4..6], &dt_raw[6..8])
        } else {
            dt_raw.to_string()
        };
        let amt_raw = tag_val(block, "TRNAMT").unwrap_or("0");
        let signed = Decimal::from_str(&amt_raw.replace(',', "")).unwrap_or(Decimal::ZERO);
        let is_credit = signed >= Decimal::ZERO;
        let reference = tag_val(block, "FITID").unwrap_or("").to_string();
        let name = tag_val(block, "NAME").unwrap_or("");
        let memo = tag_val(block, "MEMO").unwrap_or("");
        let narration = if !memo.is_empty() && !name.is_empty() {
            format!("{name} — {memo}")
        } else if !memo.is_empty() {
            memo.to_string()
        } else {
            name.to_string()
        };
        out.push(BankStatementLine {
            date,
            amount: signed.abs().round_dp(2),
            is_credit,
            reference,
            narration,
        });
        cursor = &after[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_connected_banks_145_plus() {
        let banks = connected_banks_directory();
        assert!(banks.len() >= 145, "Expected 145+ banks, got {}", banks.len());
    }

    #[test]
    fn test_parse_payment_reverse_file() {
        let csv = "BatchRef,Beneficiary,AccountNo,Amount,UTR,Status,Reason\n\
                   BAT1,Acme,111,15000.50,UTR123,PROCESSED,OK\n\
                   BAT1,Beta,222,400.00,UTR456,REJECTED,Bad IFSC\n";
        let rows = parse_payment_reverse_file(csv);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].status, ReversePaymentStatus::Processed);
        assert_eq!(rows[0].amount, Decimal::from_str("15000.50").unwrap());
        assert_eq!(rows[1].status, ReversePaymentStatus::Rejected);
    }

    #[test]
    fn test_parse_mt940_and_ofx() {
        let mt = ":61:2612141214C25000,00NTRFNONREF//NEFT-1\n:86:Acme Receipt\n:61:2612141214D4200,50NTRFNONREF//CHQ-2\n:86:Rent\n";
        let ml = parse_mt940(mt);
        assert_eq!(ml.len(), 2);
        assert!(ml[0].is_credit && ml[0].amount == Decimal::from(25000));
        assert!(!ml[1].is_credit && ml[1].amount == Decimal::from_str("4200.50").unwrap());

        let ofx = "<STMTTRN><DTPOSTED>20261214<TRNAMT>1200.25<FITID>F1<NAME>Acme<MEMO>Inv</STMTTRN>\
                   <STMTTRN><DTPOSTED>20261214<TRNAMT>-300.00<FITID>F2<NAME>Rent</STMTTRN>";
        let ol = parse_ofx(ofx);
        assert_eq!(ol.len(), 2);
        assert!(ol[0].is_credit && ol[0].date == "2026-12-14");
        assert!(!ol[1].is_credit && ol[1].amount == Decimal::from(300));
    }
}
