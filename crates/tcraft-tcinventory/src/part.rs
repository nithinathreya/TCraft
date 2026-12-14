//! Hierarchical Parts, Categories, Variants, Multi-Level BOMs & QC Test Templates.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PartCategoryNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub description: String,
    pub default_location_id: Option<String>,
    pub structural: bool,
    pub pathstring: String,
}

impl Default for PartCategoryNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent_id: None,
            name: String::new(),
            description: String::new(),
            default_location_id: None,
            structural: false,
            pathstring: String::new(),
        }
    }
}

/// Computes canonical materialized `pathstring` values (e.g., `"Electronics/Passive/Resistors"`).
pub fn rebuild_category_paths(categories: &mut [PartCategoryNode]) {
    let by_id: HashMap<String, (Option<String>, String)> = categories
        .iter()
        .map(|c| (c.id.clone(), (c.parent_id.clone(), c.name.clone())))
        .collect();

    for cat in categories.iter_mut() {
        let mut parts = Vec::new();
        let mut cur_id = Some(cat.id.clone());
        let mut visited = HashSet::new();
        while let Some(id) = cur_id {
            if !visited.insert(id.clone()) {
                break; // guard against malformed category cycles
            }
            if let Some((parent, name)) = by_id.get(&id) {
                parts.push(name.clone());
                cur_id = parent.clone();
            } else {
                break;
            }
        }
        parts.reverse();
        cat.pathstring = parts.join("/");
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PartSpec {
    pub id: String,
    pub stock_item_id: String,
    pub category_id: Option<String>,
    pub name: String,
    pub ipn: String,
    pub revision: String,
    pub description: String,
    pub variant_of_part_id: Option<String>,
    pub is_template: bool,
    pub is_assembly: bool,
    pub is_component: bool,
    pub is_trackable: bool,
    pub is_purchaseable: bool,
    pub is_salable: bool,
    pub is_virtual: bool,
    pub locked: bool,
    pub minimum_stock: Decimal,
    pub default_expiry_days: Option<u32>,
    pub parameters: HashMap<String, String>,
}

impl Default for PartSpec {
    fn default() -> Self {
        Self {
            id: String::new(),
            stock_item_id: String::new(),
            category_id: None,
            name: String::new(),
            ipn: String::new(),
            revision: "A".to_string(),
            description: String::new(),
            variant_of_part_id: None,
            is_template: false,
            is_assembly: false,
            is_component: true,
            is_trackable: false,
            is_purchaseable: true,
            is_salable: true,
            is_virtual: false,
            locked: false,
            minimum_stock: Decimal::ZERO,
            default_expiry_days: None,
            parameters: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BomSubstitute {
    pub part_id: String,
    pub note: String,
}

impl Default for BomSubstitute {
    fn default() -> Self {
        Self {
            part_id: String::new(),
            note: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BomLine {
    pub id: String,
    pub parent_part_id: String,
    pub sub_part_id: String,
    pub quantity: Decimal,
    pub overage_pct: Decimal,
    pub consumable: bool,
    pub optional: bool,
    pub allow_variants: bool,
    pub inherited: bool,
    pub substitutes: Vec<BomSubstitute>,
    pub checksum_hash: String,
}

impl Default for BomLine {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent_part_id: String::new(),
            sub_part_id: String::new(),
            quantity: Decimal::ONE,
            overage_pct: Decimal::ZERO,
            consumable: false,
            optional: false,
            allow_variants: false,
            inherited: false,
            substitutes: Vec::new(),
            checksum_hash: String::new(),
        }
    }
}

impl BomLine {
    pub fn compute_checksum(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.parent_part_id.as_bytes());
        hasher.update(b"|");
        hasher.update(self.sub_part_id.as_bytes());
        hasher.update(b"|");
        hasher.update(self.quantity.to_string().as_bytes());
        hasher.update(b"|");
        hasher.update(self.overage_pct.to_string().as_bytes());
        hasher.update(b"|");
        hasher.update(if self.consumable { b"1" } else { b"0" });
        hasher.update(if self.optional { b"1" } else { b"0" });
        let digest = hasher.finalize();
        digest.iter().map(|b| format!("{:02x}", b)).collect()
    }

    pub fn refresh_checksum(&mut self) {
        self.checksum_hash = self.compute_checksum();
    }

    pub fn effective_qty_per_unit(&self) -> Decimal {
        let hundred = Decimal::from(100);
        self.quantity * (Decimal::ONE + self.overage_pct / hundred)
    }
}

/// DFS cycle prevention: rejects adding `sub_part_id` under `parent_part_id` if
/// `sub_part_id == parent_part_id` or `parent_part_id` is reachable from `sub_part_id`.
pub fn validate_bom_addition(
    boms: &[BomLine],
    parent_part_id: &str,
    sub_part_id: &str,
) -> Result<(), String> {
    if parent_part_id.trim().is_empty() || sub_part_id.trim().is_empty() {
        return Err("Parent and sub-part IDs are required.".to_string());
    }
    if parent_part_id == sub_part_id {
        return Err("BOM cycle detected: a part cannot reference itself.".to_string());
    }

    let mut stack = vec![sub_part_id.to_string()];
    let mut visited = HashSet::new();
    while let Some(cur) = stack.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        for line in boms {
            if line.parent_part_id == cur {
                if line.sub_part_id == parent_part_id {
                    return Err(format!(
                        "BOM cycle detected: adding '{}' under '{}' creates an indirect loop via '{}'.",
                        sub_part_id, parent_part_id, cur
                    ));
                }
                stack.push(line.sub_part_id.clone());
            }
        }
    }
    Ok(())
}

/// Computes how many assemblies of `part_id` can be built from currently available stock,
/// accounting for non-consumable/non-optional lines, overage %, and substitute parts.
pub fn can_build_quantity<F>(
    part_id: &str,
    boms: &[BomLine],
    parts: &[PartSpec],
    available_stock_fn: F,
) -> Decimal
where
    F: Fn(&str) -> Decimal,
{
    let lines: Vec<&BomLine> = boms
        .iter()
        .filter(|b| b.parent_part_id == part_id && !b.consumable && !b.optional)
        .collect();
    if lines.is_empty() {
        return Decimal::ZERO;
    }

    let mut max_builds: Option<Decimal> = None;
    for line in lines {
        let req = line.effective_qty_per_unit();
        if req <= Decimal::ZERO {
            continue;
        }
        let mut avail = available_stock_fn(&line.sub_part_id);
        for sub in &line.substitutes {
            avail += available_stock_fn(&sub.part_id);
        }
        if line.allow_variants {
            for p in parts {
                if p.variant_of_part_id.as_deref() == Some(line.sub_part_id.as_str()) {
                    avail += available_stock_fn(&p.id);
                }
            }
        }
        let possible = (avail / req).floor();
        max_builds = Some(match max_builds {
            Some(cur) => cur.min(possible),
            None => possible,
        });
    }
    max_builds.unwrap_or(Decimal::ZERO).max(Decimal::ZERO)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PartTestTemplate {
    pub id: String,
    pub part_id: String,
    pub test_name: String,
    pub required: bool,
    pub requires_value: bool,
    pub choices: Vec<String>,
}

impl Default for PartTestTemplate {
    fn default() -> Self {
        Self {
            id: String::new(),
            part_id: String::new(),
            test_name: String::new(),
            required: true,
            requires_value: false,
            choices: Vec::new(),
        }
    }
}
