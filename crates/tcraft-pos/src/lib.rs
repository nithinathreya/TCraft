//! Point of Sale Offline Sync Queue, Hardware Traits & Restaurant Mode (Floors, Tables, KOT).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Offline-First Sync Queue (Idempotent Outbox)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PosSyncStatus {
    Pending,
    Synced,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosOfflineOrder {
    pub id: String,
    pub local_seq: u64,
    pub terminal_id: String,
    pub created_at: String,
    pub customer_name: String,
    pub total_amount: Decimal,
    pub idempotency_key: String,
    pub status: PosSyncStatus,
    pub payload_json: String,
}

pub fn enqueue_offline_order(
    queue: &mut Vec<PosOfflineOrder>,
    terminal_id: &str,
    created_at: &str,
    customer_name: &str,
    total_amount: Decimal,
    payload_json: String,
) -> PosOfflineOrder {
    let seq = queue.len() as u64 + 1;
    let order = PosOfflineOrder {
        id: format!("pos_off_{}_{}", terminal_id, seq),
        local_seq: seq,
        terminal_id: terminal_id.to_string(),
        created_at: created_at.to_string(),
        customer_name: customer_name.to_string(),
        total_amount,
        idempotency_key: format!("{}-{}", terminal_id, seq),
        status: PosSyncStatus::Pending,
        payload_json,
    };
    queue.push(order.clone());
    order
}

/// Idempotently merges an incoming offline POS order into the server order list.
/// Returns `true` if inserted, `false` if already present (`idempotency_key` deduplication).
pub fn merge_idempotent_pos_orders(
    server_orders: &mut Vec<PosOfflineOrder>,
    mut incoming: PosOfflineOrder,
) -> bool {
    if server_orders
        .iter()
        .any(|o| o.idempotency_key == incoming.idempotency_key)
    {
        return false;
    }
    incoming.status = PosSyncStatus::Synced;
    server_orders.push(incoming);
    true
}

// ---------------------------------------------------------------------------
// 2. Hardware Abstraction Traits
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscPosReceipt {
    pub store_name: String,
    pub order_no: String,
    pub lines: Vec<(String, Decimal, Decimal)>,
    pub total: Decimal,
    pub footer: String,
}

pub trait EscPosPrinter {
    fn print_receipt(&self, receipt: &EscPosReceipt) -> Result<String, String>;
    fn kick_cash_drawer(&self) -> Result<(), String>;
    fn is_connected(&self) -> bool;
}

pub trait WeighingScale {
    fn read_weight_kg(&self) -> Result<Decimal, String>;
    fn is_connected(&self) -> bool;
}

pub trait CustomerDisplay {
    fn show_message(&self, line1: &str, line2: &str) -> Result<(), String>;
    fn is_connected(&self) -> bool;
}

#[derive(Debug, Clone, Default)]
pub struct SimulatedPosHardware {
    pub printer_online: bool,
    pub scale_online: bool,
    pub display_online: bool,
    pub mock_weight_kg: Decimal,
}

impl EscPosPrinter for SimulatedPosHardware {
    fn print_receipt(&self, receipt: &EscPosReceipt) -> Result<String, String> {
        if !self.printer_online {
            return Err("ESC/POS printer offline".to_string());
        }
        Ok(format!(
            "{}\nOrder: {}\nItems: {}\nTotal: ₹{}\n{}",
            receipt.store_name,
            receipt.order_no,
            receipt.lines.len(),
            receipt.total,
            receipt.footer
        ))
    }

    fn kick_cash_drawer(&self) -> Result<(), String> {
        if !self.printer_online {
            return Err("Printer offline for drawer kick".to_string());
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.printer_online
    }
}

impl WeighingScale for SimulatedPosHardware {
    fn read_weight_kg(&self) -> Result<Decimal, String> {
        if !self.scale_online {
            return Err("Weighing scale offline".to_string());
        }
        Ok(self.mock_weight_kg)
    }

    fn is_connected(&self) -> bool {
        self.scale_online
    }
}

impl CustomerDisplay for SimulatedPosHardware {
    fn show_message(&self, _line1: &str, _line2: &str) -> Result<(), String> {
        if !self.display_online {
            return Err("Customer display offline".to_string());
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.display_online
    }
}

/// Network TCP ESC/POS thermal printer (typically port 9100).
#[derive(Debug, Clone)]
pub struct TcpEscPosPrinter {
    pub host: String,
    pub port: u16,
}

impl EscPosPrinter for TcpEscPosPrinter {
    fn print_receipt(&self, receipt: &EscPosReceipt) -> Result<String, String> {
        use std::io::Write;
        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = std::net::TcpStream::connect(&addr)
            .map_err(|e| format!("ESC/POS TCP connect {} failed: {}", addr, e))?;
        let mut payload = Vec::new();
        payload.extend_from_slice(&[0x1B, 0x40]); // ESC @ initialize
        payload.extend_from_slice(format!("{}\nOrder: {}\n", receipt.store_name, receipt.order_no).as_bytes());
        for (name, qty, amt) in &receipt.lines {
            payload.extend_from_slice(format!("{} x{}  {}\n", name, qty, amt).as_bytes());
        }
        payload.extend_from_slice(format!("TOTAL: {}\n{}\n\n\n", receipt.total, receipt.footer).as_bytes());
        payload.extend_from_slice(&[0x1D, 0x56, 0x00]); // GS V 0 full cut
        stream.write_all(&payload).map_err(|e| format!("ESC/POS write failed: {}", e))?;
        Ok(format!("Printed {} bytes to {}", payload.len(), addr))
    }

    fn kick_cash_drawer(&self) -> Result<(), String> {
        use std::io::Write;
        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = std::net::TcpStream::connect(&addr)
            .map_err(|e| format!("ESC/POS TCP connect {} failed: {}", addr, e))?;
        stream
            .write_all(&[0x1B, 0x70, 0x00, 0x19, 0xFA])
            .map_err(|e| format!("Drawer kick write failed: {}", e))?;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        std::net::TcpStream::connect(format!("{}:{}", self.host, self.port)).is_ok()
    }
}

// ---------------------------------------------------------------------------
// 3. Restaurant Mode (Floors, Tables, KOT Routing & Split Bills)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableStatus {
    Free,
    Occupied,
    BillPrinted,
}

impl TableStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Occupied => "Occupied",
            Self::BillPrinted => "Bill Printed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiningTable {
    pub id: String,
    pub floor_id: String,
    pub name: String,
    pub seats: u8,
    pub x: f32,
    pub y: f32,
    pub status: TableStatus,
    pub current_order_id: Option<String>,
    pub tip_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloorPlan {
    pub id: String,
    pub name: String,
    pub tables: Vec<DiningTable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KotDestination {
    Kitchen,
    Bar,
    Dessert,
}

impl KotDestination {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Kitchen => "Kitchen",
            Self::Bar => "Bar",
            Self::Dessert => "Dessert",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KotItem {
    pub product_name: String,
    pub qty: Decimal,
    pub unit_price: Decimal,
    pub category: String,
    pub seat_no: u8,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KitchenOrderTicket {
    pub id: String,
    pub table_name: String,
    pub destination: KotDestination,
    pub created_at: String,
    pub items: Vec<KotItem>,
    pub status: String,
}

pub fn route_items_to_kots(
    table_name: &str,
    items: &[KotItem],
    now: &str,
) -> Vec<KitchenOrderTicket> {
    let mut kitchen = Vec::new();
    let mut bar = Vec::new();
    let mut dessert = Vec::new();

    for it in items {
        let cat = it.category.to_lowercase();
        if cat.contains("bar") || cat.contains("drink") || cat.contains("beverage") {
            bar.push(it.clone());
        } else if cat.contains("dessert") || cat.contains("pastry") {
            dessert.push(it.clone());
        } else {
            kitchen.push(it.clone());
        }
    }

    let mut out = Vec::new();
    for (dest, list) in [
        (KotDestination::Kitchen, kitchen),
        (KotDestination::Bar, bar),
        (KotDestination::Dessert, dessert),
    ] {
        if !list.is_empty() {
            out.push(KitchenOrderTicket {
                id: format!("kot_{}_{}", table_name, dest.label().to_lowercase()),
                table_name: table_name.to_string(),
                destination: dest,
                created_at: now.to_string(),
                items: list,
                status: "Sent".to_string(),
            });
        }
    }
    out
}

/// Return newly added or increased-qty cart items since the last KOT print.
pub fn diff_cart_for_kot(current: &[KotItem], previously_sent: &[KotItem]) -> Vec<KotItem> {
    let mut delta = Vec::new();
    for item in current {
        let prev_qty: Decimal = previously_sent
            .iter()
            .filter(|p| p.product_name == item.product_name && p.seat_no == item.seat_no)
            .map(|p| p.qty)
            .sum();
        if item.qty > prev_qty {
            let mut copy = item.clone();
            copy.qty = item.qty - prev_qty;
            delta.push(copy);
        }
    }
    delta
}

pub fn split_bill_by_seat(items: &[KotItem], tip_total: Decimal) -> Vec<(u8, Decimal)> {
    let mut seats: Vec<u8> = items.iter().map(|i| i.seat_no).collect();
    seats.sort_unstable();
    seats.dedup();
    let tip_per_seat = if seats.is_empty() {
        Decimal::ZERO
    } else {
        (tip_total / Decimal::from(seats.len() as u32)).round_dp(2)
    };
    seats
        .into_iter()
        .map(|s| {
            let sub: Decimal = items
                .iter()
                .filter(|i| i.seat_no == s)
                .map(|i| (i.qty * i.unit_price).round_dp(2))
                .sum();
            (s, sub + tip_per_seat)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pos_idempotent_sync_and_kot_routing() {
        let mut queue = Vec::new();
        let ord = enqueue_offline_order(
            &mut queue,
            "TERM-1",
            "2026-12-12T10:00:00Z",
            "Walk-in",
            Decimal::from(450),
            "{}".into(),
        );
        let mut server = Vec::new();
        assert!(merge_idempotent_pos_orders(&mut server, ord.clone()));
        assert!(!merge_idempotent_pos_orders(&mut server, ord));
        assert_eq!(server.len(), 1);

        let items = vec![
            KotItem {
                product_name: "Paneer Tikka".into(),
                qty: Decimal::from(2),
                unit_price: Decimal::from(250),
                category: "Main Course".into(),
                seat_no: 1,
                notes: "Less spicy".into(),
            },
            KotItem {
                product_name: "Fresh Lime Soda".into(),
                qty: Decimal::ONE,
                unit_price: Decimal::from(90),
                category: "Beverages".into(),
                seat_no: 2,
                notes: "".into(),
            },
        ];
        let kots = route_items_to_kots("T-04", &items, "2026-12-12T10:05:00");
        assert_eq!(kots.len(), 2);
        let split = split_bill_by_seat(&items, Decimal::from(40));
        assert_eq!(split, vec![(1, Decimal::from(520)), (2, Decimal::from(110))]);

        let delta = diff_cart_for_kot(&items, &items[..1]);
        assert_eq!(delta.len(), 1);
        assert_eq!(delta[0].product_name, "Fresh Lime Soda");
    }
}
