//! Open Food Facts API integration using `openfoodfacts-rust`.
//!
//! Provides barcode lookup and popular Indian grocery product fetching
//! against `https://in.openfoodfacts.org/api/v2/` without blocking Tokio
//! runtimes (each blocking HTTP call runs on a dedicated OS thread).

use crate::models::{Company, StockItem, Taxability};
use openfoodfacts::{self as off, Locale, Output};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

const USER_AGENT: &str = "TCraftPOS/0.1 (https://github.com/frappe/books)";
const PRODUCT_FIELDS: &str = "code,product_name,product_name_en,brands,categories,quantity";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OpenFoodFactsProduct {
    pub barcode: String,
    pub name: String,
    pub brands: String,
    pub categories: String,
    pub quantity: String,
}

impl OpenFoodFactsProduct {
    pub fn display_name(&self) -> String {
        let base = self.name.trim();
        let brand = self.brands.split(',').next().unwrap_or("").trim();
        let qty = self.quantity.trim();
        let mut out = if !brand.is_empty() && !base.to_lowercase().contains(&brand.to_lowercase()) {
            format!("{} ({})", base, brand)
        } else {
            base.to_string()
        };
        if !qty.is_empty() && !out.to_lowercase().contains(&qty.to_lowercase()) {
            out.push_str(&format!(" - {}", qty));
        }
        out
    }
}

fn build_in_client() -> Result<off::OffClient<off::V2>, String> {
    off::v2()
        .locale(Locale::from("in"))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("Failed to build Open Food Facts client: {}", e))
}

/// Look up a single barcode on `in.openfoodfacts.org` using the `openfoodfacts` v2 client.
pub fn fetch_product_by_barcode(barcode: &str) -> Result<Option<OpenFoodFactsProduct>, String> {
    let code = barcode.trim().to_string();
    if code.is_empty() {
        return Ok(None);
    }
    std::thread::spawn(move || {
        let client = build_in_client()?;
        let output = Output::new()
            .locale(Locale::from("in"))
            .fields(PRODUCT_FIELDS);
        let resp = client
            .product(&code, Some(output))
            .map_err(|e| format!("Open Food Facts request failed: {}", e))?;
        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(format!("Open Food Facts HTTP {}", resp.status()));
        }
        let json: Value = resp
            .json()
            .map_err(|e| format!("Failed to parse Open Food Facts JSON: {}", e))?;
        Ok(parse_off_product_json(&json, &code))
    })
    .join()
    .map_err(|_| "Open Food Facts lookup thread panicked".to_string())?
}

/// Search `in.openfoodfacts.org` by product name and return matching products (with barcodes),
/// sorted by popularity (`unique_scans_n`).
pub fn search_products_by_name(query: &str) -> Result<Vec<OpenFoodFactsProduct>, String> {
    let q = query.trim().to_string();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    std::thread::spawn(move || -> Result<Vec<OpenFoodFactsProduct>, String> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| format!("Failed to create HTTP runtime: {}", e))?;
        rt.block_on(async move {
            let client = reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .map_err(|e| format!("Failed to build HTTP client: {}", e))?;
            let resp = client
                .get("https://search.openfoodfacts.org/search")
                .query(&[
                    ("q", q.as_str()),
                    ("page_size", "10"),
                    ("fields", PRODUCT_FIELDS),
                ])
                .send()
                .await;

            match resp {
                Ok(r) if r.status().is_success() => {
                    let json: Value = r
                        .json()
                        .await
                        .map_err(|e| format!("Failed to parse Open Food Facts search JSON: {}", e))?;
                    return Ok(parse_off_search_json(&json));
                }
                _ => {}
            }

            let resp = client
                .get("https://in.openfoodfacts.org/cgi/search.pl")
                .query(&[
                    ("search_terms", q.as_str()),
                    ("search_simple", "1"),
                    ("action", "process"),
                    ("json", "1"),
                    ("sort_by", "unique_scans_n"),
                    ("page_size", "10"),
                    ("fields", PRODUCT_FIELDS),
                ])
                .send()
                .await
                .map_err(|e| format!("Open Food Facts name search failed: {}", e))?;
            if !resp.status().is_success() {
                return Err(format!("Open Food Facts search HTTP {}", resp.status()));
            }
            let json: Value = resp
                .json()
                .await
                .map_err(|e| format!("Failed to parse Open Food Facts search JSON: {}", e))?;
            Ok(parse_off_search_json(&json))
        })
    })
    .join()
    .map_err(|_| "Open Food Facts name search thread panicked".to_string())?
}

/// Look up a product on Open Food Facts by barcode (if `query` is numeric) or by product name.
pub fn lookup_barcode_or_name(query: &str) -> Result<Option<OpenFoodFactsProduct>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(None);
    }
    if q.len() >= 4 && q.chars().all(|c| c.is_ascii_digit()) {
        fetch_product_by_barcode(q)
    } else {
        Ok(search_products_by_name(q)?.into_iter().next())
    }
}

/// Fetch popular food products sold in Indian grocery stores via `openfoodfacts` v2 API.
///
/// Uses `SortBy::Popularity` (`unique_scans_n`) with `countries=india`, and optionally
/// fetches additional pages from `products_by("country", "india", ...)` deduplicated by barcode.
pub fn fetch_popular_indian_groceries(extra_pages: usize) -> Result<Vec<OpenFoodFactsProduct>, String> {
    std::thread::spawn(move || {
        let client = build_in_client()?;
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        let mut last_err: Option<String> = None;
        for attempt in 0..2 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            let query = client
                .query()
                .criteria("countries", "india", None)
                .sort_by(off::search::SortBy::Popularity);
            let output = Output::new()
                .locale(Locale::from("in"))
                .fields(PRODUCT_FIELDS);
            match client.search(query, Some(output)) {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(json) = resp.json::<Value>() {
                        for item in parse_off_search_json(&json) {
                            if seen.insert(item.barcode.clone()) {
                                results.push(item);
                            }
                        }
                        last_err = None;
                        break;
                    }
                }
                Ok(resp) => {
                    last_err = Some(format!("Open Food Facts search HTTP {}", resp.status()));
                }
                Err(e) => {
                    last_err = Some(format!("Open Food Facts search failed: {}", e));
                }
            }
        }

        let pages = extra_pages.max(1);
        for page in 1..=pages {
            let page_out = Output::new()
                .locale(Locale::from("in"))
                .pagination(page, 50)
                .fields(PRODUCT_FIELDS);
            if let Ok(resp) = client.products_by("country", "india", Some(page_out)) {
                if resp.status().is_success() {
                    if let Ok(val) = resp.json::<Value>() {
                        for item in parse_off_search_json(&val) {
                            if seen.insert(item.barcode.clone()) {
                                results.push(item);
                            }
                        }
                    }
                }
            }
        }

        if results.is_empty() {
            if let Some(err) = last_err {
                return Err(err);
            }
        }

        Ok(results)
    })
    .join()
    .map_err(|_| "Open Food Facts sync thread panicked".to_string())?
}

pub fn parse_off_product_json(root: &Value, fallback_code: &str) -> Option<OpenFoodFactsProduct> {
    let status = root.get("status").and_then(Value::as_i64).unwrap_or(0);
    if status != 1 {
        return None;
    }
    let prod = root.get("product")?;
    extract_product_fields(prod, Some(fallback_code))
}

pub fn parse_off_search_json(root: &Value) -> Vec<OpenFoodFactsProduct> {
    let arr = root
        .get("products")
        .and_then(Value::as_array)
        .or_else(|| root.get("hits").and_then(Value::as_array));
    let Some(arr) = arr else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|p| extract_product_fields(p, None))
        .collect()
}

fn value_as_joined_string(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}

fn extract_product_fields(prod: &Value, fallback_code: Option<&str>) -> Option<OpenFoodFactsProduct> {
    let barcode = prod
        .get("code")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(fallback_code.map(str::trim).filter(|s| !s.is_empty()))?
        .to_string();

    let name = prod
        .get("product_name_en")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            prod.get("product_name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })?
        .to_string();

    let brands = value_as_joined_string(prod.get("brands"));
    let categories = value_as_joined_string(prod.get("categories"));
    let quantity = prod
        .get("quantity")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    Some(OpenFoodFactsProduct {
        barcode,
        name,
        brands,
        categories,
        quantity,
    })
}

fn infer_food_hsn_and_gst(categories: &str) -> (&'static str, f64) {
    let c = categories.to_lowercase();
    if c.contains("biscuit") || c.contains("cookie") || c.contains("snack") || c.contains("chips") {
        ("1905", 18.0)
    } else if c.contains("beverage") || c.contains("juice") || c.contains("soda") || c.contains("drink") {
        ("2202", 12.0)
    } else if c.contains("dairy") || c.contains("milk") || c.contains("paneer") || c.contains("ghee") {
        ("0401", 5.0)
    } else if c.contains("tea") || c.contains("coffee") || c.contains("spice") {
        ("0902", 5.0)
    } else if c.contains("rice") || c.contains("flour") || c.contains("atta") || c.contains("cereal") {
        ("1101", 5.0)
    } else {
        ("2106", 5.0)
    }
}

pub fn product_to_stock_item(p: &OpenFoodFactsProduct) -> StockItem {
    let (hsn, gst) = infer_food_hsn_and_gst(&p.categories);
    let primary_cat = p
        .categories
        .split(',')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Grocery")
        .to_string();
    StockItem {
        id: format!("OFF-{}", p.barcode),
        name: p.display_name(),
        group: "Groceries (Open Food Facts)".into(),
        category: primary_cat,
        unit: "NOS".into(),
        godown: "Main Location".into(),
        hsn_sac: hsn.into(),
        taxability: Taxability::Taxable,
        gst_rate: crate::models::dec(gst),
        cess_rate: crate::models::Decimal::ZERO,
        opening_qty: crate::models::Decimal::ZERO,
        opening_rate: crate::models::Decimal::ZERO,
        standard_selling_price: crate::models::Decimal::ZERO,
        is_service: false,
        barcode: p.barcode.clone(),
    }
}

/// Merge Open Food Facts products into `company.stock_items`, skipping any barcode already present.
pub fn merge_products_into_company(company: &mut Company, products: &[OpenFoodFactsProduct]) -> usize {
    let mut existing_barcodes: HashSet<String> = company
        .stock_items
        .iter()
        .map(|it| it.barcode.trim().to_ascii_lowercase())
        .filter(|b| !b.is_empty())
        .collect();

    let mut added = 0;
    for prod in products {
        let key = prod.barcode.trim().to_ascii_lowercase();
        if key.is_empty() || !existing_barcodes.insert(key) {
            continue;
        }
        company.stock_items.push(product_to_stock_item(prod));
        added += 1;
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_blank_company;
    use serde_json::json;

    #[test]
    fn parses_single_product_and_converts_to_stock_item() {
        let payload = json!({
            "code": "8901063010017",
            "status": 1,
            "product": {
                "code": "8901063010017",
                "product_name": "Parle-G Original Gluco Biscuits",
                "brands": "Parle",
                "categories": "Snacks, Sweet snacks, Biscuits",
                "quantity": "250 g"
            }
        });
        let prod = parse_off_product_json(&payload, "8901063010017").expect("should parse product");
        assert_eq!(prod.barcode, "8901063010017");
        assert_eq!(prod.display_name(), "Parle-G Original Gluco Biscuits - 250 g");

        let item = product_to_stock_item(&prod);
        assert_eq!(item.id, "OFF-8901063010017");
        assert_eq!(item.barcode, "8901063010017");
        assert_eq!(item.hsn_sac, "1905");
        assert_eq!(item.gst_rate, crate::models::dec(18.0));
    }

    #[test]
    fn parses_search_results_and_merges_without_duplicates() {
        let search_payload = json!({
            "count": 2,
            "products": [
                {
                    "code": "8901058851298",
                    "product_name_en": "Maggi 2-Minute Noodles Masala",
                    "brands": "Maggi, Nestlé",
                    "categories": "Noodles",
                    "quantity": "280 g"
                },
                {
                    "code": "8901262010016",
                    "product_name": "Amul Butter",
                    "brands": "Amul",
                    "categories": "Dairies, Butter",
                    "quantity": "100 g"
                },
                {
                    "code": "8909999999999"
                }
            ]
        });

        let parsed = parse_off_search_json(&search_payload);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].barcode, "8901058851298");
        assert_eq!(parsed[1].barcode, "8901262010016");

        let mut comp = create_blank_company("c1", "Test Store", "Maharashtra", "27", "");
        comp.stock_items.clear();
        assert_eq!(merge_products_into_company(&mut comp, &parsed), 2);
        assert_eq!(merge_products_into_company(&mut comp, &parsed), 0);
        assert_eq!(comp.stock_items.len(), 2);
    }

    #[test]
    #[ignore]
    fn live_api_smoke_test() {
        let popular = fetch_popular_indian_groceries(1).expect("popular groceries fetch failed");
        println!("Popular Indian groceries count: {}", popular.len());
        for p in popular.iter().take(5) {
            println!("  {} -> {}", p.barcode, p.display_name());
        }
        assert!(!popular.is_empty(), "expected non-empty popular Indian groceries");

        let first_bc = &popular[0].barcode;
        let prod = fetch_product_by_barcode(first_bc).expect("barcode fetch failed");
        println!("Single barcode ({}) result: {:?}", first_bc, prod);
        assert!(prod.is_some(), "expected {} to be found", first_bc);

        let by_name = lookup_barcode_or_name("Parle-G").expect("name lookup failed");
        println!("Name lookup ('Parle-G') result: {:?}", by_name);
        assert!(by_name.is_some(), "expected Parle-G name lookup to return a barcode");
    }
}
