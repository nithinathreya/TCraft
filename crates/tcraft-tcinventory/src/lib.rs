//! Hierarchical Parts, Serialized Stock Locations, Build Orders, Supplier Pricing & Orders.
//! Uses `rust_decimal::Decimal` strictly for all quantities, prices, costs, and percentages.

pub mod barcode;
pub mod build;
pub mod orders;
pub mod part;
pub mod stock;

pub use barcode::*;
pub use build::*;
pub use orders::*;
pub use part::*;
pub use stock::*;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TcInventoryWorkspace {
    pub categories: Vec<PartCategoryNode>,
    pub parts: Vec<PartSpec>,
    pub boms: Vec<BomLine>,
    pub test_templates: Vec<PartTestTemplate>,
    pub locations: Vec<StockLocationNode>,
    pub stock_instances: Vec<StockInstance>,
    pub stock_history: Vec<StockHistoryEntry>,
    pub build_orders: Vec<BuildOrder>,
    pub build_lines: Vec<BuildLine>,
    pub build_allocations: Vec<BuildAllocation>,
    pub supplier_parts: Vec<SupplierPart>,
    pub purchase_orders: Vec<PurchaseOrder>,
    pub sales_orders: Vec<SalesOrder>,
    pub return_orders: Vec<ReturnOrder>,
    pub transfer_orders: Vec<TransferOrder>,
}

impl TcInventoryWorkspace {
    pub fn available_qty_for_part(&self, part_id: &str, today_ymd: &str) -> Decimal {
        self.stock_instances
            .iter()
            .filter(|i| {
                i.part_id == part_id
                    && i.is_in_stock()
                    && i.status != StockStatus::Quarantined
                    && !i.is_expired(today_ymd)
            })
            .map(|i| i.quantity)
            .sum()
    }

    pub fn seeded_demo() -> Self {
        let mut ws = Self::default();
        ws.categories = vec![
            PartCategoryNode {
                id: "cat_elec".into(),
                parent_id: None,
                name: "Electronics".into(),
                description: "Electronic assemblies & components".into(),
                structural: true,
                ..Default::default()
            },
            PartCategoryNode {
                id: "cat_pcba".into(),
                parent_id: Some("cat_elec".into()),
                name: "PCB Assemblies".into(),
                description: "Finished controller boards".into(),
                default_location_id: Some("loc_fg".into()),
                ..Default::default()
            },
            PartCategoryNode {
                id: "cat_comp".into(),
                parent_id: Some("cat_elec".into()),
                name: "Components".into(),
                description: "Discrete & passive parts".into(),
                default_location_id: Some("loc_a1".into()),
                ..Default::default()
            },
        ];
        rebuild_category_paths(&mut ws.categories);

        ws.locations = vec![
            StockLocationNode {
                id: "loc_wh".into(),
                parent_id: None,
                name: "Main Warehouse".into(),
                structural: true,
                ..Default::default()
            },
            StockLocationNode {
                id: "loc_a1".into(),
                parent_id: Some("loc_wh".into()),
                name: "Aisle-A / Bin-1".into(),
                description: "Raw components".into(),
                ..Default::default()
            },
            StockLocationNode {
                id: "loc_fg".into(),
                parent_id: Some("loc_wh".into()),
                name: "Finished Goods".into(),
                description: "Ready-to-ship assemblies".into(),
                ..Default::default()
            },
            StockLocationNode {
                id: "loc_qc".into(),
                parent_id: Some("loc_wh".into()),
                name: "QC Quarantine".into(),
                description: "Hold area for inspection".into(),
                ..Default::default()
            },
        ];
        rebuild_location_paths(&mut ws.locations);

        ws.parts = vec![
            PartSpec {
                id: "p_ctrl".into(),
                category_id: Some("cat_pcba".into()),
                name: "Smart Controller v2".into(),
                ipn: "ASM-CTRL-002".into(),
                revision: "B".into(),
                is_assembly: true,
                is_component: false,
                is_trackable: true,
                is_salable: true,
                minimum_stock: Decimal::from(5),
                ..Default::default()
            },
            PartSpec {
                id: "p_mcu".into(),
                category_id: Some("cat_comp".into()),
                name: "ARM Cortex-M4 MCU".into(),
                ipn: "IC-MCU-405".into(),
                revision: "A".into(),
                is_component: true,
                is_purchaseable: true,
                minimum_stock: Decimal::from(20),
                parameters: HashMap::from([("Package".into(), "LQFP-64".into())]),
                ..Default::default()
            },
            PartSpec {
                id: "p_mcu_alt".into(),
                category_id: Some("cat_comp".into()),
                name: "ARM Cortex-M4 MCU (Alt)".into(),
                ipn: "IC-MCU-407".into(),
                revision: "A".into(),
                is_component: true,
                is_purchaseable: true,
                ..Default::default()
            },
            PartSpec {
                id: "p_pcb".into(),
                category_id: Some("cat_comp".into()),
                name: "4-Layer Bare PCB".into(),
                ipn: "PCB-CTRL-4L".into(),
                revision: "B".into(),
                is_component: true,
                is_purchaseable: true,
                minimum_stock: Decimal::from(10),
                ..Default::default()
            },
        ];

        let mut bl1 = BomLine {
            id: "bom_1".into(),
            parent_part_id: "p_ctrl".into(),
            sub_part_id: "p_mcu".into(),
            quantity: Decimal::from(2),
            overage_pct: Decimal::ZERO,
            substitutes: vec![BomSubstitute {
                part_id: "p_mcu_alt".into(),
                note: "Pin-compatible drop-in".into(),
            }],
            ..Default::default()
        };
        bl1.refresh_checksum();
        let mut bl2 = BomLine {
            id: "bom_2".into(),
            parent_part_id: "p_ctrl".into(),
            sub_part_id: "p_pcb".into(),
            quantity: Decimal::ONE,
            overage_pct: Decimal::from(5),
            ..Default::default()
        };
        bl2.refresh_checksum();
        ws.boms = vec![bl1, bl2];

        ws.test_templates = vec![PartTestTemplate {
            id: "tt_pwr".into(),
            part_id: "p_ctrl".into(),
            test_name: "Power-On Self Test".into(),
            required: true,
            requires_value: true,
            choices: vec!["PASS".into(), "FAIL".into()],
        }];

        ws.stock_instances = vec![
            StockInstance {
                id: "si_mcu_1".into(),
                part_id: "p_mcu".into(),
                location_id: "loc_a1".into(),
                batch: "B-2026-10".into(),
                quantity: Decimal::from(30),
                status: StockStatus::Ok,
                unit_purchase_price: Decimal::from(240),
                expiry_date: Some("2027-06-30".into()),
                created_at: "2026-10-01".into(),
                ..Default::default()
            },
            StockInstance {
                id: "si_pcb_1".into(),
                part_id: "p_pcb".into(),
                location_id: "loc_a1".into(),
                batch: "B-PCB-04".into(),
                quantity: Decimal::from(25),
                status: StockStatus::Ok,
                unit_purchase_price: Decimal::from(180),
                created_at: "2026-10-05".into(),
                ..Default::default()
            },
            StockInstance {
                id: "si_ctrl_1".into(),
                part_id: "p_ctrl".into(),
                location_id: "loc_fg".into(),
                serial: Some("CTRL-0001".into()),
                batch: "FG-2026-12".into(),
                quantity: Decimal::ONE,
                status: StockStatus::Ok,
                unit_purchase_price: Decimal::from(760),
                created_at: "2026-12-01".into(),
                test_results: vec![StockTestResult {
                    test_name: "Power-On Self Test".into(),
                    passed: true,
                    value: "3.31V OK".into(),
                    notes: "Passed burn-in".into(),
                    timestamp_utc: "2026-12-01T10:00:00Z".into(),
                    user: "admin".into(),
                }],
                ..Default::default()
            },
        ];

        let (bo, lines) = create_build_order(
            BuildOrder {
                id: "bo_1".into(),
                reference: "BO-2026-001".into(),
                part_id: "p_ctrl".into(),
                destination_location_id: "loc_fg".into(),
                quantity: Decimal::from(5),
                overhead_cost: Decimal::from(500),
                status: BuildStatus::Pending,
                created_at: "2026-12-12".into(),
                target_date: "2026-12-20".into(),
                notes: "December production batch".into(),
                ..Default::default()
            },
            &ws.boms,
        );
        ws.build_orders.push(bo);
        ws.build_lines = lines;

        ws.supplier_parts = vec![SupplierPart {
            id: "sp_1".into(),
            part_id: "p_mcu".into(),
            supplier_name: "Apex Semiconductors".into(),
            sku: "APX-M4-405".into(),
            mpn: "STM32F405RGT6".into(),
            pack_quantity: Decimal::from(10),
            price_breaks: vec![
                SupplierPriceBreak {
                    quantity_min: Decimal::ONE,
                    unit_price: Decimal::from(2600),
                    currency: "INR".into(),
                },
                SupplierPriceBreak {
                    quantity_min: Decimal::from(50),
                    unit_price: Decimal::from(2200),
                    currency: "INR".into(),
                },
            ],
            ..Default::default()
        }];

        ws.purchase_orders = vec![PurchaseOrder {
            id: "po_1".into(),
            reference: "PO-2026-101".into(),
            supplier_name: "Apex Semiconductors".into(),
            status: PoStatus::Placed,
            order_date: "2026-12-10".into(),
            target_date: "2026-12-18".into(),
            lines: vec![PurchaseOrderLine {
                id: "pol_1".into(),
                part_id: "p_mcu".into(),
                supplier_part_id: Some("sp_1".into()),
                quantity: Decimal::from(50),
                received_qty: Decimal::from(10),
                unit_price: Decimal::from(220),
                destination_location_id: "loc_a1".into(),
            }],
            ..Default::default()
        }];

        ws.sales_orders = vec![SalesOrder {
            id: "so_1".into(),
            reference: "SO-2026-201".into(),
            customer_name: "Orion Automation Pvt Ltd".into(),
            status: SoStatus::Pending,
            order_date: "2026-12-12".into(),
            lines: vec![SalesOrderLine {
                id: "sol_1".into(),
                part_id: "p_ctrl".into(),
                quantity: Decimal::from(3),
                shipped_qty: Decimal::ZERO,
                unit_price: Decimal::from(1450),
            }],
            shipments: vec![SalesOrderShipment {
                id: "sh_1".into(),
                reference: "SHP-001".into(),
                tracking_number: "BLUEDART-9876".into(),
                ..Default::default()
            }],
            ..Default::default()
        }];

        ws
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_pathstring_tree() {
        let mut cats = vec![
            PartCategoryNode { id: "c1".into(), name: "Electronics".into(), structural: true, ..Default::default() },
            PartCategoryNode { id: "c2".into(), parent_id: Some("c1".into()), name: "Passive".into(), ..Default::default() },
            PartCategoryNode { id: "c3".into(), parent_id: Some("c2".into()), name: "Resistors".into(), ..Default::default() },
        ];
        rebuild_category_paths(&mut cats);
        assert_eq!(cats[0].pathstring, "Electronics");
        assert_eq!(cats[1].pathstring, "Electronics/Passive");
        assert_eq!(cats[2].pathstring, "Electronics/Passive/Resistors");
    }

    #[test]
    fn test_bom_cycle_detection_rejects_indirect_loop() {
        let boms = vec![
            BomLine { id: "1".into(), parent_part_id: "A".into(), sub_part_id: "B".into(), ..Default::default() },
            BomLine { id: "2".into(), parent_part_id: "B".into(), sub_part_id: "C".into(), ..Default::default() },
        ];
        assert!(validate_bom_addition(&boms, "A", "A").is_err());
        assert!(validate_bom_addition(&boms, "C", "A").is_err());
        assert!(validate_bom_addition(&boms, "A", "D").is_ok());
    }

    #[test]
    fn test_can_build_quantity_with_substitutes() {
        let boms = vec![BomLine {
            id: "1".into(),
            parent_part_id: "ASM".into(),
            sub_part_id: "MCU".into(),
            quantity: Decimal::from(2),
            substitutes: vec![BomSubstitute { part_id: "MCU_ALT".into(), note: "".into() }],
            ..Default::default()
        }];
        let qty = can_build_quantity("ASM", &boms, &[], |pid| match pid {
            "MCU" => Decimal::from(3),
            "MCU_ALT" => Decimal::from(5),
            _ => Decimal::ZERO,
        });
        assert_eq!(qty, Decimal::from(4)); // (3+5)/2 = 4
    }

    #[test]
    fn test_split_move_merge_preserves_total_qty() {
        let mut insts = vec![StockInstance {
            id: "s1".into(),
            part_id: "p1".into(),
            location_id: "L1".into(),
            batch: "B1".into(),
            quantity: Decimal::from(100),
            status: StockStatus::Ok,
            ..Default::default()
        }];
        let mut hist = Vec::new();
        let child_id = split_stock(&mut insts, &mut hist, "s1", Decimal::from(40), "s2".into(), None, "u", "t").unwrap();
        assert_eq!(child_id, "s2");
        move_stock(&mut insts, &mut hist, "s2", Decimal::from(40), "L2", None, "u", "t").unwrap();
        move_stock(&mut insts, &mut hist, "s2", Decimal::from(40), "L1", None, "u", "t").unwrap();
        merge_stock(&mut insts, &mut hist, "s2", "s1", "u", "t").unwrap();
        let total: Decimal = insts.iter().map(|i| i.quantity).sum();
        assert_eq!(total, Decimal::from(100));
        assert_eq!(insts.len(), 1);
        assert!(hist.len() >= 4);
    }

    #[test]
    fn test_serialize_stock_enforces_unique_serials() {
        let mut insts = vec![StockInstance {
            id: "bulk".into(),
            part_id: "p1".into(),
            location_id: "L1".into(),
            quantity: Decimal::from(5),
            status: StockStatus::Ok,
            ..Default::default()
        }];
        let mut hist = Vec::new();
        assert!(serialize_stock(&mut insts, &mut hist, "bulk", &["SN1".into(), "SN1".into()], "ser", "u", "t").is_err());
        let created = serialize_stock(&mut insts, &mut hist, "bulk", &["SN1".into(), "SN2".into()], "ser", "u", "t").unwrap();
        assert_eq!(created.len(), 2);
        assert_eq!(insts[0].quantity, Decimal::from(3));
        assert!(serialize_stock(&mut insts, &mut hist, "bulk", &["SN2".into()], "ser2", "u", "t").is_err());
    }

    #[test]
    fn test_install_and_uninstall_assembly_genealogy() {
        let mut insts = vec![
            StockInstance { id: "asm".into(), part_id: "A".into(), location_id: "FG".into(), quantity: Decimal::ONE, status: StockStatus::Ok, ..Default::default() },
            StockInstance { id: "cmp".into(), part_id: "C".into(), location_id: "BIN".into(), serial: Some("C1".into()), quantity: Decimal::ONE, status: StockStatus::Ok, ..Default::default() },
        ];
        let mut hist = Vec::new();
        install_into_assembly(&mut insts, &mut hist, "cmp", "asm", "u", "t").unwrap();
        assert!(!insts[1].is_in_stock());
        uninstall_from_assembly(&mut insts, &mut hist, "cmp", "BIN", "u", "t").unwrap();
        assert!(insts[1].is_in_stock());
    }

    #[test]
    fn test_fefo_auto_allocation_skips_expired_and_quarantined() {
        let boms = vec![BomLine { id: "b1".into(), parent_part_id: "A".into(), sub_part_id: "C".into(), quantity: Decimal::from(5), ..Default::default() }];
        let (bo, mut lines) = create_build_order(
            BuildOrder { id: "bo1".into(), part_id: "A".into(), quantity: Decimal::ONE, ..Default::default() },
            &boms,
        );
        let insts = vec![
            StockInstance { id: "exp".into(), part_id: "C".into(), quantity: Decimal::from(10), status: StockStatus::Ok, expiry_date: Some("2025-01-01".into()), created_at: "2024-01-01".into(), ..Default::default() },
            StockInstance { id: "quar".into(), part_id: "C".into(), quantity: Decimal::from(10), status: StockStatus::Quarantined, expiry_date: Some("2027-01-01".into()), created_at: "2026-01-01".into(), ..Default::default() },
            StockInstance { id: "later".into(), part_id: "C".into(), quantity: Decimal::from(10), status: StockStatus::Ok, expiry_date: Some("2028-01-01".into()), created_at: "2026-01-01".into(), ..Default::default() },
            StockInstance { id: "soon".into(), part_id: "C".into(), quantity: Decimal::from(5), status: StockStatus::Ok, expiry_date: Some("2027-02-01".into()), created_at: "2026-02-01".into(), ..Default::default() },
        ];
        let mut allocs = Vec::new();
        let shortages = auto_allocate_build(&bo.id, &mut lines, &mut allocs, &boms, &insts, "2026-12-14");
        assert!(shortages.is_empty());
        assert_eq!(allocs.len(), 1);
        assert_eq!(allocs[0].stock_instance_id, "soon");
    }

    #[test]
    fn test_complete_build_blocks_on_failed_required_qc_test() {
        let mut bo = BuildOrder { id: "bo1".into(), reference: "BO-1".into(), part_id: "A".into(), destination_location_id: "FG".into(), quantity: Decimal::ONE, status: BuildStatus::Production, ..Default::default() };
        let mut lines = Vec::new();
        let mut allocs = Vec::new();
        let mut insts = vec![StockInstance {
            id: "out1".into(),
            part_id: "A".into(),
            location_id: "FG".into(),
            quantity: Decimal::ONE,
            status: StockStatus::Attention,
            test_results: vec![StockTestResult { test_name: "HiPot".into(), passed: false, ..Default::default() }],
            ..Default::default()
        }];
        let mut hist = Vec::new();
        let tpls = vec![PartTestTemplate { id: "t1".into(), part_id: "A".into(), test_name: "HiPot".into(), required: true, ..Default::default() }];
        let err = complete_build_output(&mut bo, &mut lines, &mut allocs, &mut insts, &mut hist, &tpls, "out1".into(), Decimal::ONE, "B1".into(), false, "u", "t");
        assert!(err.is_err());
    }

    #[test]
    fn test_complete_build_computes_exact_unit_cost() {
        let boms = vec![BomLine { id: "b1".into(), parent_part_id: "A".into(), sub_part_id: "C".into(), quantity: Decimal::from(2), ..Default::default() }];
        let (mut bo, mut lines) = create_build_order(
            BuildOrder { id: "bo1".into(), reference: "BO-1".into(), part_id: "A".into(), destination_location_id: "FG".into(), quantity: Decimal::from(2), overhead_cost: Decimal::from(100), status: BuildStatus::Production, ..Default::default() },
            &boms,
        );
        let mut insts = vec![StockInstance { id: "c1".into(), part_id: "C".into(), quantity: Decimal::from(10), status: StockStatus::Ok, unit_purchase_price: Decimal::from(50), created_at: "2026-01-01".into(), ..Default::default() }];
        let mut allocs = Vec::new();
        auto_allocate_build(&bo.id, &mut lines, &mut allocs, &boms, &insts, "2026-12-14");
        let mut hist = Vec::new();
        let post = complete_build_output(&mut bo, &mut lines, &mut allocs, &mut insts, &mut hist, &[], "out1".into(), Decimal::from(2), "B1".into(), false, "u", "t").unwrap();
        // 4 * 50 = 200 raw material + 100 overhead = 300 / 2 = 150 unit cost
        assert_eq!(post.raw_material_cost, Decimal::from(200));
        assert_eq!(post.unit_cost, Decimal::from(150));
    }

    #[test]
    fn test_supplier_price_break_and_pack_conversion() {
        let sp = SupplierPart {
            id: "sp1".into(),
            pack_quantity: Decimal::from(10),
            price_breaks: vec![
                SupplierPriceBreak { quantity_min: Decimal::ONE, unit_price: Decimal::from(1000), currency: "INR".into() },
                SupplierPriceBreak { quantity_min: Decimal::from(50), unit_price: Decimal::from(800), currency: "INR".into() },
            ],
            ..Default::default()
        };
        assert_eq!(resolve_supplier_unit_price(&sp, Decimal::from(10)), Some(Decimal::from(100)));
        assert_eq!(resolve_supplier_unit_price(&sp, Decimal::from(50)), Some(Decimal::from(80)));
    }

    #[test]
    fn test_po_partial_receive_creates_stock_instances() {
        let mut po = PurchaseOrder {
            id: "po1".into(),
            reference: "PO-1".into(),
            lines: vec![PurchaseOrderLine { id: "l1".into(), part_id: "p1".into(), quantity: Decimal::from(10), unit_price: Decimal::from(25), ..Default::default() }],
            ..Default::default()
        };
        let mut insts = Vec::new();
        let mut hist = Vec::new();
        receive_po_line(&mut po, "l1", Decimal::from(4), "BIN1", "B1".into(), None, "si1".into(), &mut insts, &mut hist, "u", "t").unwrap();
        assert_eq!(po.status, PoStatus::Placed);
        assert_eq!(insts.len(), 1);
        assert_eq!(insts[0].quantity, Decimal::from(4));
        receive_po_line(&mut po, "l1", Decimal::from(6), "BIN1", "B2".into(), None, "si2".into(), &mut insts, &mut hist, "u", "t").unwrap();
        assert_eq!(po.status, PoStatus::Complete);
        assert_eq!(insts.len(), 2);
    }

    #[test]
    fn test_so_multi_shipment_and_rma_restock() {
        let mut insts = vec![StockInstance { id: "fg1".into(), part_id: "p1".into(), quantity: Decimal::from(10), status: StockStatus::Ok, ..Default::default() }];
        let mut hist = Vec::new();
        let mut so = SalesOrder {
            id: "so1".into(),
            reference: "SO-1".into(),
            lines: vec![SalesOrderLine { id: "l1".into(), part_id: "p1".into(), quantity: Decimal::from(5), unit_price: Decimal::from(100), ..Default::default() }],
            shipments: vec![SalesOrderShipment { id: "sh1".into(), reference: "SH1".into(), ..Default::default() }],
            allocations: vec![SalesOrderAllocation { id: "a1".into(), line_id: "l1".into(), shipment_id: "sh1".into(), stock_instance_id: "fg1".into(), quantity: Decimal::from(5) }],
            ..Default::default()
        };
        let inv = complete_sales_shipment(&mut so, "sh1", "2026-12-14", &mut insts, &mut hist, "u", "t").unwrap();
        assert_eq!(inv.len(), 1);
        assert_eq!(so.status, SoStatus::Shipped);
        assert_eq!(insts[0].quantity, Decimal::from(5));

        let mut rma = ReturnOrder {
            id: "r1".into(),
            reference: "RMA-1".into(),
            lines: vec![ReturnOrderLine { id: "rl1".into(), stock_instance_id: "fg1".into(), outcome: ReturnOutcome::Quarantine, refund_amount: Decimal::from(100) }],
            ..Default::default()
        };
        let refund = complete_return_order(&mut rma, &mut insts, &mut hist, "u", "t").unwrap();
        assert_eq!(refund, Decimal::from(100));
        assert_eq!(insts[0].status, StockStatus::Quarantined);
    }

    #[test]
    fn test_qr_barcode_parser() {
        assert_eq!(parse_tcinventory_qr(r#"{"part":"p_ctrl"}"#), TcBarcodePayload::Part("p_ctrl".into()));
        assert_eq!(parse_tcinventory_qr(r#"{"stockitem":"si_1"}"#), TcBarcodePayload::StockItem("si_1".into()));
        assert_eq!(parse_tcinventory_qr(r#"{"build":"bo_1"}"#), TcBarcodePayload::Build("bo_1".into()));
        assert_eq!(parse_tcinventory_qr("8901234567890"), TcBarcodePayload::External("8901234567890".into()));
    }
}
