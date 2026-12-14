use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDiff {
    pub field: String,
    pub old_value: String,
    pub new_value: String,
}

/// Computes deterministic field-level `Old -> New` diffs between two JSON-like snapshots.
pub fn compute_version_diff(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<FieldDiff> {
    let mut diffs = Vec::new();
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let old_v = before.get(k).cloned().unwrap_or_default();
        let new_v = after.get(k).cloned().unwrap_or_default();
        if old_v != new_v {
            diffs.push(FieldDiff {
                field: k.clone(),
                old_value: old_v,
                new_value: new_v,
            });
        }
    }
    diffs
}
