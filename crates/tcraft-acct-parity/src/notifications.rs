use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationSeverity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppNotification {
    pub id: String,
    pub title: String,
    pub message: String,
    pub severity: NotificationSeverity,
    pub target_screen: String,
    pub read: bool,
    pub snoozed_until_epoch: Option<i64>,
}

pub fn is_notification_visible(n: &AppNotification, now_epoch: i64) -> bool {
    match n.snoozed_until_epoch {
        Some(until) => now_epoch >= until,
        None => true,
    }
}

pub fn active_unread_count(items: &[AppNotification], now_epoch: i64) -> usize {
    items
        .iter()
        .filter(|n| !n.read && is_notification_visible(n, now_epoch))
        .count()
}

pub const AED_SYMBOL: &str = "\u{20C3}";
pub const SAR_SYMBOL: &str = "\u{20C1}";

pub fn to_xml_currency_entity(code: &str) -> &'static str {
    match code {
        "AED" => "&#8387;",
        "SAR" => "&#8385;",
        "INR" => "&#8377;",
        _ => "",
    }
}

pub fn to_json_currency_escape(code: &str) -> &'static str {
    match code {
        "AED" => "\\u20c3",
        "SAR" => "\\u20c1",
        "INR" => "\\u20b9",
        _ => "",
    }
}
