#[derive(Debug, Clone, Copy)]
pub struct HsnSacEntry {
    pub code: &'static str,
    pub description: &'static str,
    pub gst_rate: f64,
    pub is_service: bool,
    pub unit: &'static str,
}

pub const HSN_SAC_CATALOG: &[HsnSacEntry] = &[
    // Electronics & IT Hardware (HSN)
    HsnSacEntry { code: "84713010", description: "Laptops, Notebooks & Portable Computers", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "84714190", description: "Desktop Computers & Workstations", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "84717020", description: "Hard Disk Drives, SSD & Storage Units", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "84433210", description: "Laser / Inkjet Printers & Plotters", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "85285200", description: "Computer Monitors & LED Displays", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "85171300", description: "Smartphones & Mobile Handsets", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "85176290", description: "Routers, Switches & Networking Gear", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "85044090", description: "UPS, Inverters & Power Adapters", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "85235100", description: "USB Flash Drives & Memory Cards", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "84733099", description: "Keyboards, Mice & Computer Accessories", gst_rate: 18.0, is_service: false, unit: "NOS" },
    // Office Stationery & Paper
    HsnSacEntry { code: "48025690", description: "A4 Printing & Copier Paper", gst_rate: 12.0, is_service: false, unit: "PAC" },
    HsnSacEntry { code: "48201020", description: "Account Books, Registers & Notebooks", gst_rate: 12.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "96081019", description: "Ball Point Pens & Markers", gst_rate: 18.0, is_service: false, unit: "PCS" },
    // Furniture & Appliances
    HsnSacEntry { code: "94031010", description: "Office Metal Desks, Cabinets & Tables", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "94013000", description: "Ergonomic Swivel Office Chairs", gst_rate: 18.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "84151010", description: "Split / Window Air Conditioners", gst_rate: 28.0, is_service: false, unit: "NOS" },
    // FMCG, Grocery & Food
    HsnSacEntry { code: "10063020", description: "Basmati & Non-Basmati Milled Rice (Packaged)", gst_rate: 5.0, is_service: false, unit: "KGS" },
    HsnSacEntry { code: "11010000", description: "Wheat Flour / Atta (Pre-packaged)", gst_rate: 5.0, is_service: false, unit: "KGS" },
    HsnSacEntry { code: "04021010", description: "Skimmed Milk Powder & Dairy", gst_rate: 5.0, is_service: false, unit: "KGS" },
    HsnSacEntry { code: "09023020", description: "Black Tea & Packaged Tea Leaves", gst_rate: 5.0, is_service: false, unit: "KGS" },
    HsnSacEntry { code: "19053100", description: "Biscuits, Cookies & Bakery", gst_rate: 18.0, is_service: false, unit: "PAC" },
    HsnSacEntry { code: "22011010", description: "Packaged Mineral / Drinking Water", gst_rate: 18.0, is_service: false, unit: "BTL" },
    // Pharma & Healthcare
    HsnSacEntry { code: "30049099", description: "Medicaments & Pharmaceutical Formulations", gst_rate: 12.0, is_service: false, unit: "BOX" },
    HsnSacEntry { code: "90189099", description: "Medical & Diagnostic Instruments", gst_rate: 12.0, is_service: false, unit: "NOS" },
    // Textiles & Apparel
    HsnSacEntry { code: "61091000", description: "Cotton T-Shirts & Knitwear", gst_rate: 5.0, is_service: false, unit: "PCS" },
    HsnSacEntry { code: "62034200", description: "Men's Cotton Trousers & Denim", gst_rate: 12.0, is_service: false, unit: "PCS" },
    // Hardware, Industrial & Auto
    HsnSacEntry { code: "72142090", description: "TMT Steel Bars & Rods", gst_rate: 18.0, is_service: false, unit: "KGS" },
    HsnSacEntry { code: "25232910", description: "Ordinary Portland Cement", gst_rate: 28.0, is_service: false, unit: "BAG" },
    HsnSacEntry { code: "32089090", description: "Industrial Paints & Varnishes", gst_rate: 18.0, is_service: false, unit: "LTR" },
    HsnSacEntry { code: "40112010", description: "Commercial Truck & Bus Radial Tyres", gst_rate: 28.0, is_service: false, unit: "NOS" },
    HsnSacEntry { code: "87089900", description: "Motor Vehicle Spare Parts & Accessories", gst_rate: 28.0, is_service: false, unit: "NOS" },
    // Services (SAC 99xx)
    HsnSacEntry { code: "998314", description: "IT Design, Software Development & Support Services", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "998313", description: "IT Consulting & Systems Integration", gst_rate: 18.0, is_service: true, unit: "HRS" },
    HsnSacEntry { code: "998221", description: "Accounting, Auditing & Bookkeeping (CA Services)", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "998222", description: "Tax Consultancy & GST Return Filing Services", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "998211", description: "Legal Advisory & Representation Services", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "996511", description: "Road Freight Transport Services (GTA - Forward Charge 12%)", gst_rate: 12.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "996519", description: "Road Freight Transport Services (GTA - RCM 5%)", gst_rate: 5.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "996729", description: "Warehousing, Cold Storage & Logistics Handling", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "997212", description: "Commercial Property Rental / Leasing", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "998361", description: "Advertising & Digital Marketing Services", gst_rate: 18.0, is_service: true, unit: "NOS" },
    HsnSacEntry { code: "995411", description: "Construction Services (Commercial Buildings)", gst_rate: 18.0, is_service: true, unit: "NOS" },
];

pub fn full_hsn_sac_catalog() -> &'static [HsnSacEntry] {
    static CATALOG: std::sync::OnceLock<Vec<HsnSacEntry>> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut out = Vec::with_capacity(23_000);
        let mut seen = std::collections::HashSet::with_capacity(23_000);
        for &entry in HSN_SAC_CATALOG {
            if seen.insert(entry.code) {
                out.push(entry);
            }
        }
        for (code, desc) in parse_hsn_sac_csv(include_str!("../assets/hsn_sac_master.csv")) {
            if !seen.contains(code.as_str()) {
                let code_static: &'static str = Box::leak(code.into_boxed_str());
                let desc_static: &'static str = Box::leak(desc.into_boxed_str());
                seen.insert(code_static);
                out.push(HsnSacEntry {
                    code: code_static,
                    description: desc_static,
                    gst_rate: 18.0,
                    is_service: code_static.starts_with("99"),
                    unit: "NOS",
                });
            }
        }
        out
    })
}

fn parse_hsn_sac_csv(csv: &str) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(23_000);
    let mut fields: Vec<String> = Vec::with_capacity(2);
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = csv.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else if ch != '\r' {
                cur.push(ch);
            }
        } else {
            match ch {
                '"' if cur.is_empty() => in_quotes = true,
                ',' => {
                    fields.push(std::mem::take(&mut cur));
                }
                '\n' => {
                    fields.push(std::mem::take(&mut cur));
                    if fields.len() >= 2 {
                        let code = fields[0].trim();
                        let desc = fields[1].trim();
                        if !code.is_empty() && !desc.is_empty() && code != "code" {
                            rows.push((code.to_string(), desc.to_string()));
                        }
                    }
                    fields.clear();
                }
                '\r' => {}
                _ => cur.push(ch),
            }
        }
    }
    if !cur.is_empty() || !fields.is_empty() {
        fields.push(cur);
        if fields.len() >= 2 {
            let code = fields[0].trim();
            let desc = fields[1].trim();
            if !code.is_empty() && !desc.is_empty() && code != "code" {
                rows.push((code.to_string(), desc.to_string()));
            }
        }
    }
    rows
}

fn contains_ignore_ascii_case(haystack: &str, needle_lower: &str) -> bool {
    let n = needle_lower.as_bytes();
    if n.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .windows(n.len())
        .any(|w| w.iter().zip(n).all(|(a, b)| a.to_ascii_lowercase() == *b))
}

pub fn search_hsn_sac(query: &str) -> Vec<&'static HsnSacEntry> {
    let q = query.trim().to_ascii_lowercase();
    let catalog = full_hsn_sac_catalog();
    if q.is_empty() {
        return catalog.iter().collect();
    }
    catalog
        .iter()
        .filter(|e| {
            contains_ignore_ascii_case(e.code, &q)
                || contains_ignore_ascii_case(e.description, &q)
                || (q == "sac" && e.is_service)
                || (q == "hsn" && !e.is_service)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hsn_sac_lookup_matches_goods_and_services() {
        let laptops = search_hsn_sac("8471");
        assert!(!laptops.is_empty());
        assert_eq!(laptops[0].gst_rate, 18.0);
        assert!(!laptops[0].is_service);

        let ca = search_hsn_sac("Auditing");
        assert!(!ca.is_empty());
        assert!(ca[0].is_service);
        assert_eq!(ca[0].code, "998221");
    }

    #[test]
    fn test_full_csv_catalog_loaded_with_hsn_and_sac() {
        assert!(full_hsn_sac_catalog().len() > 20_000);
        let horses = search_hsn_sac("01011010");
        assert!(!horses.is_empty());
        assert!(!horses[0].is_service);
        assert!(horses[0].description.contains("HORSES"));

        let transport = search_hsn_sac("996541");
        assert!(!transport.is_empty());
        assert!(transport[0].is_service);
        assert!(transport[0].description.contains("Multimodal Transport"));
    }
}
