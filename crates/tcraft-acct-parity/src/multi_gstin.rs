use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyGstin {
    pub id: String,
    pub gstin: String,
    pub state_code: String,
    pub registration_type: String, // Regular, Composition, SEZ, ISD
    pub is_primary: bool,
}

pub fn filter_by_gstin<'a, T>(
    items: &'a [T],
    gstin_id: &str,
    get_id: impl Fn(&T) -> &str,
) -> Vec<&'a T> {
    items.iter().filter(|x| get_id(x) == gstin_id).collect()
}
