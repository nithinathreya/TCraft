use super::*;

impl TCraftApp {
    pub(super) fn draw_voucher_entry(&mut self, ctx: &Context, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.horizontal(|ui| {
            ui.heading(
                RichText::new(format!(
                    "{} Voucher ({})",
                    self.draft_voucher.voucher_type.label(),
                    self.draft_voucher.voucher_type.shortcut()
                ))
                .strong(),
            );
            ui.separator();
            if self.draft_voucher.voucher_type.supports_items() {
                if ui
                    .button(format!("Ctrl+H: Mode ({})", self.draft_voucher.mode.label()))
                    .clicked()
                {
                    self.draft_voucher.mode = self.draft_voucher.mode.next();
                    self.recalculate_draft_voucher();
                }
            }
            ui.checkbox(&mut self.draft_voucher.is_post_dated, "Ctrl+T: Post-Dated");
            ui.checkbox(&mut self.draft_voucher.is_optional, "Ctrl+L: Optional");
            ui.checkbox(&mut self.draft_voucher.is_proforma, "Pro-Forma");
            ui.checkbox(&mut self.draft_voucher.allow_zero_valued, "Zero-Valued");
            if let Some(eid) = self.editing_voucher_id.clone() {
                if ui.button("↩ Reverse Entry").clicked() {
                    let rev_date = self.active_date.clone();
                    match crate::accounting::reverse_voucher_in_company(
                        self.active_company_mut(),
                        &eid,
                        &rev_date,
                        "Reversed from Voucher Entry",
                        true,
                    ) {
                        Ok(rev_id) => {
                            self.set_status(format!("Created immutable reversal voucher ({rev_id})."), false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
        });
        let gst_regs = self.active_company().gst_registrations.clone();
        if !gst_regs.is_empty()
            || matches!(
                self.draft_voucher.voucher_type,
                VoucherType::CreditNote | VoucherType::DebitNote | VoucherType::Receipt | VoucherType::Sales
            )
        {
            ui.horizontal_wrapped(|ui| {
                if !gst_regs.is_empty() {
                    let sel_lbl = self
                        .draft_voucher
                        .gstin_id
                        .as_deref()
                        .and_then(|gid| gst_regs.iter().find(|g| g.id == gid))
                        .map(|g| format!("{} ({})", g.state, g.gstin))
                        .unwrap_or_else(|| "Default GSTIN".to_string());
                    egui::ComboBox::from_id_salt("vch_gstin_reg_combo")
                        .selected_text(sel_lbl)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.draft_voucher.gstin_id, None, "Default GSTIN");
                            for g in &gst_regs {
                                ui.selectable_value(
                                    &mut self.draft_voucher.gstin_id,
                                    Some(g.id.clone()),
                                    format!("{} ({})", g.state, g.gstin),
                                );
                            }
                        });
                }
                if matches!(self.draft_voucher.voucher_type, VoucherType::CreditNote | VoucherType::DebitNote) {
                    ui.label("Orig Inv:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.original_invoice_no).hint_text("INV/26-27/001").desired_width(110.0));
                    ui.label("Orig Date:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.original_invoice_date).hint_text("YYYY-MM-DD").desired_width(90.0));
                    egui::ComboBox::from_id_salt("vch_cdnr_reason_combo")
                        .selected_text(if self.draft_voucher.cdnr_reason_code.is_empty() {
                            "CDNR Reason"
                        } else {
                            self.draft_voucher.cdnr_reason_code.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for r in [
                                "01-Sales Return",
                                "02-Post Sale Discount",
                                "03-Deficiency in Services",
                                "04-Correction in Invoice",
                                "05-Change in POS",
                                "06-Finalization",
                                "07-Others",
                            ] {
                                ui.selectable_value(&mut self.draft_voucher.cdnr_reason_code, r.to_string(), r);
                            }
                        });
                }
                if self.draft_voucher.voucher_type == VoucherType::Receipt {
                    ui.checkbox(&mut self.draft_voucher.is_advance_receipt_11a, "Adv Receipt (11A)");
                }
                if self.draft_voucher.voucher_type == VoucherType::Sales {
                    ui.checkbox(&mut self.draft_voucher.is_advance_adjusted_11b, "Adv Adjusted (11B)");
                    ui.label("ECO Sec 9(5) GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.eco_sec_9_5_gstin).hint_text("Optional 15-char").desired_width(130.0));
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            if self.draft_voucher.voucher_type == VoucherType::Sales && self.draft_voucher.grand_total > Decimal::ZERO {
                if ui.button("🔗 Send Payment Link").clicked() {
                    use tcraft_accounting::PaymentProvider;
                    let gp = tcraft_accounting::GatewayProvider {
                        provider: tcraft_accounting::PaymentProviderKind::Razorpay,
                        merchant_id: self.active_company().id.clone(),
                    };
                    let req = tcraft_accounting::PaymentLinkRequest {
                        voucher_id: self.draft_voucher.id.clone(),
                        voucher_number: self.draft_voucher.voucher_number.clone(),
                        amount: self.draft_voucher.grand_total,
                        currency: "INR".into(),
                        customer_name: "Customer".into(),
                        customer_email: String::new(),
                        customer_phone: String::new(),
                    };
                    match gp.generate_payment_link(&req) {
                        Ok(res) => {
                            self.draft_voucher.payment_link_url = Some(res.url.clone());
                            self.draft_voucher.payment_provider_ref = Some(res.provider_ref);
                            self.set_status(format!("Payment link generated: {}", res.url), false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
            if ui.button("Alt+A: GST Analysis").clicked() {
                self.show_gst_analysis = true;
            }
            if ui.button("Alt+C: +Ledger").clicked() {
                self.show_quick_ledger = true;
            }
            if ui.button("📋 Ctrl+I: More Details").clicked() {
                self.show_more_details = true;
                self.more_details_focus_pending = true;
            }
        });
        ui.separator();

        // Header fields
        egui::Grid::new("v_hdr_grid")
            .num_columns(4)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Voucher No:");
                let r_vno = ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.voucher_number).desired_width(175.0));
                if self.tab_first_input_focus_pending {
                    r_vno.request_focus();
                    self.tab_first_input_focus_pending = false;
                }
                ui.label("Date (YYYY-MM-DD):");
                ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.date).desired_width(125.0));
                ui.end_row();

                if !comp.payment_terms.is_empty() && self.draft_voucher.voucher_type.supports_items() {
                    ui.label("Payment Term:");
                    let selected_pt = self
                        .draft_voucher
                        .payment_term_id
                        .as_deref()
                        .and_then(|id| comp.payment_terms.iter().find(|p| p.id == id))
                        .map(|p| p.name.as_str())
                        .unwrap_or("Immediate");
                    egui::ComboBox::from_id_salt("v_pt_combo")
                        .selected_text(selected_pt)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.draft_voucher.payment_term_id, None, "Immediate");
                            for pt in &comp.payment_terms {
                                ui.selectable_value(
                                    &mut self.draft_voucher.payment_term_id,
                                    Some(pt.id.clone()),
                                    &pt.name,
                                );
                            }
                        });
                    if let Some(pt) = self
                        .draft_voucher
                        .payment_term_id
                        .as_deref()
                        .and_then(|id| comp.payment_terms.iter().find(|p| p.id == id))
                    {
                        let inst = tcraft_accounting::compute_installments(
                            pt,
                            &self.draft_voucher.date,
                            self.draft_voucher.grand_total,
                        );
                        if let Some(first) = inst.first() {
                            ui.label(format!("Due: {} (₹{:.2})", first.date, first.amount));
                        }
                    } else if let Some(url) = &self.draft_voucher.payment_link_url {
                        ui.label(format!("Pay Link: {url}"));
                    }
                    ui.end_row();
                }

                if self.draft_voucher.voucher_type.supports_items() {
                    ui.label("Party A/c Name:");
                    let party_name = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == self.draft_voucher.party_ledger_id)
                        .map(|l| l.name.clone())
                        .unwrap_or_else(|| "Select Party".into());
                    egui::ComboBox::from_id_salt("v_party_cb")
                        .selected_text(party_name)
                        .show_ui(ui, |ui| {
                            for l in &comp.ledgers {
                                if ui
                                    .selectable_label(l.id == self.draft_voucher.party_ledger_id, &l.name)
                                    .clicked()
                                {
                                    self.draft_voucher.party_ledger_id = l.id.clone();
                                    if !l.state_code.is_empty() {
                                        self.draft_voucher.place_of_supply_code = l.state_code.clone();
                                        self.draft_voucher.place_of_supply =
                                            state_name_from_code(&l.state_code).to_string();
                                    }
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });

                    ui.label("Place of Supply:");
                    let pos_text = format!(
                        "{} - {}",
                        self.draft_voucher.place_of_supply_code, self.draft_voucher.place_of_supply
                    );
                    egui::ComboBox::from_id_salt("v_pos_cb")
                        .selected_text(pos_text)
                        .show_ui(ui, |ui| {
                            for (code, name) in INDIAN_STATES {
                                if ui
                                    .selectable_label(
                                        self.draft_voucher.place_of_supply_code == *code,
                                        format!("{} - {}", code, name),
                                    )
                                    .clicked()
                                {
                                    self.draft_voucher.place_of_supply_code = (*code).to_string();
                                    self.draft_voucher.place_of_supply = (*name).to_string();
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });
                    ui.end_row();

                    ui.label("Sales/Purchase Ledger:");
                    let sp_name = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == self.draft_voucher.sales_or_purchase_ledger_id)
                        .map(|l| l.name.clone())
                        .unwrap_or_else(|| "Select Ledger".into());
                    egui::ComboBox::from_id_salt("v_sp_cb")
                        .selected_text(sp_name)
                        .show_ui(ui, |ui| {
                            for l in &comp.ledgers {
                                if ui
                                    .selectable_label(
                                        l.id == self.draft_voucher.sales_or_purchase_ledger_id,
                                        &l.name,
                                    )
                                    .clicked()
                                {
                                    self.draft_voucher.sales_or_purchase_ledger_id = l.id.clone();
                                    self.recalculate_draft_voucher();
                                }
                            }
                        });

                    let inter = is_inter_state(&comp.state_code, &self.draft_voucher.place_of_supply_code);
                    ui.label("Supply Type:");
                    ui.label(
                        RichText::new(if inter {
                            "Inter-State (IGST)"
                        } else {
                            "Intra-State (CGST + SGST)"
                        })
                        .strong()
                        .color(Color32::from_rgb(14, 92, 148)),
                    );
                    ui.end_row();
                }
            });

        ui.add_space(8.0);

        if self.draft_voucher.mode == VoucherMode::ItemInvoice
            && self.draft_voucher.voucher_type.supports_items()
        {
            ui.label(RichText::new("Item Allocation & GST Calculation").strong());
            let mut remove_idx = None;
            let mut changed = false;

            egui::Grid::new("v_items_grid")
                .striped(true)
                .num_columns(9)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Stock Item").strong());
                    ui.label(RichText::new("HSN/SAC").strong());
                    ui.label(RichText::new("Qty").strong());
                    ui.label(RichText::new("Rate").strong());
                    ui.label(RichText::new("Disc%").strong());
                    ui.label(RichText::new("GST%").strong());
                    ui.label(RichText::new("Taxable").strong());
                    ui.label(RichText::new("Total").strong());
                    ui.label("");
                    ui.end_row();

                    for (idx, line) in self.draft_voucher.items.iter_mut().enumerate() {
                        egui::ComboBox::from_id_salt(format!("item_cb_{}", idx))
                            .selected_text(&line.description)
                            .width(190.0)
                            .show_ui(ui, |ui| {
                                for it in &comp.stock_items {
                                    if ui.selectable_label(it.id == line.stock_item_id, &it.name).clicked() {
                                        line.stock_item_id = it.id.clone();
                                        line.description = it.name.clone();
                                        line.hsn_sac = it.hsn_sac.clone();
                                        line.unit = it.unit.clone();
                                        line.godown = it.godown.clone();
                                        line.gst_rate = it.gst_rate;
                                        line.rate = it.standard_selling_price;
                                        changed = true;
                                    }
                                }
                            });
                        if ui.add(egui::TextEdit::singleline(&mut line.hsn_sac).desired_width(100.0)).changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.qty, 0.5, 0.0..=100000.0, "").changed() {
                            changed = true;
                        }
                        if self.voucher_rate_inclusive && line.gst_rate > Decimal::ZERO {
                            let mut incl_rate = round2(line.rate * (Decimal::ONE + line.gst_rate / Decimal::from(100)));
                            if crate::ui_engine::drag_decimal(ui, &mut incl_rate, 10.0, 0.0..=10_000_000.0, " incl").changed() {
                                let (pre_tax, _) = split_inclusive_gst(incl_rate, line.gst_rate);
                                line.rate = pre_tax;
                                changed = true;
                            }
                        } else if crate::ui_engine::drag_decimal(ui, &mut line.rate, 10.0, 0.0..=10_000_000.0, "").changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.discount_pct, 0.5, 0.0..=100.0, "").changed() {
                            changed = true;
                        }
                        if crate::ui_engine::drag_decimal(ui, &mut line.gst_rate, 0.5, 0.0..=28.0, "").changed() {
                            changed = true;
                        }
                        ui.label(format!("{:.2}", line.taxable_value));
                        ui.label(RichText::new(format!("{:.2}", line.total)).strong());
                        if ui.button("✕").clicked() {
                            remove_idx = Some(idx);
                        }
                        ui.end_row();
                    }
                });

            if let Some(idx) = remove_idx {
                self.draft_voucher.items.remove(idx);
                changed = true;
            }
            if ui.button("+ Add Item Line").clicked() {
                if let Some(it) = comp.stock_items.first() {
                    self.draft_voucher.items.push(VoucherItemLine {
                        stock_item_id: it.id.clone(),
                        description: it.name.clone(),
                        hsn_sac: it.hsn_sac.clone(),
                        godown: it.godown.clone(),
                        qty: Decimal::ONE,
                        unit: it.unit.clone(),
                        rate: it.standard_selling_price,
                        discount_pct: Decimal::ZERO,
                        taxable_value: Decimal::ZERO,
                        gst_rate: it.gst_rate,
                        cgst: Decimal::ZERO,
                        sgst: Decimal::ZERO,
                        igst: Decimal::ZERO,
                        cess: Decimal::ZERO,
                        total: Decimal::ZERO,
                        actual_qty: None,
                        dest_godown: String::new(),
                        is_mrp_inclusive: false,
                    });
                    changed = true;
                }
            }
            if changed {
                self.recalculate_draft_voucher();
            }
        } else {
            ui.label(RichText::new("Double-Entry Ledger Lines (Dr / Cr)").strong());
            let mut remove_idx = None;
            let mut changed = false;
            egui::Grid::new("v_entries_grid")
                .striped(true)
                .num_columns(5)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Dr/Cr").strong());
                    ui.label(RichText::new("Ledger").strong());
                    ui.label(RichText::new("Amount").strong());
                    ui.label(RichText::new("Cost Centre").strong());
                    ui.label("");
                    ui.end_row();

                    for (idx, entry) in self.draft_voucher.entries.iter_mut().enumerate() {
                        if ui.button(entry.drcr.label()).clicked() {
                            entry.drcr = match entry.drcr {
                                DrCr::Dr => DrCr::Cr,
                                DrCr::Cr => DrCr::Dr,
                            };
                            changed = true;
                        }
                        let lname = comp
                            .ledgers
                            .iter()
                            .find(|l| l.id == entry.ledger_id)
                            .map(|l| l.name.clone())
                            .unwrap_or_else(|| "Select".into());
                        egui::ComboBox::from_id_salt(format!("ent_cb_{}", idx))
                            .selected_text(lname)
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                for l in &comp.ledgers {
                                    if ui.selectable_label(l.id == entry.ledger_id, &l.name).clicked() {
                                        entry.ledger_id = l.id.clone();
                                    }
                                }
                            });
                        if crate::ui_engine::drag_decimal(ui, &mut entry.amount, 50.0, 0.0..=100_000_000.0, "").changed() {
                            changed = true;
                        }
                        ui.add(egui::TextEdit::singleline(&mut entry.cost_centre).desired_width(120.0));
                        if ui.button("✕").clicked() {
                            remove_idx = Some(idx);
                        }
                        ui.end_row();
                    }
                });
            if let Some(idx) = remove_idx {
                self.draft_voucher.entries.remove(idx);
                changed = true;
            }
            if ui.button("+ Add Ledger Line").clicked() {
                let lid = comp.ledgers.first().map(|l| l.id.clone()).unwrap_or_default();
                self.draft_voucher.entries.push(VoucherLedgerEntry {
                    ledger_id: lid,
                    drcr: DrCr::Cr,
                    amount: Decimal::ZERO,
                    cost_centre: String::new(),
                });
                changed = true;
            }
            if changed {
                self.recalculate_draft_voucher();
            }
        }

        ui.add_space(6.0);
        if matches!(self.draft_voucher.voucher_type, VoucherType::Sales | VoucherType::Purchase) {
            ui.checkbox(&mut self.voucher_rate_inclusive, "F12: Rate Inclusive of GST (Auto reverse-compute taxable rate)");
        }
        if matches!(self.draft_voucher.voucher_type, VoucherType::Payment | VoucherType::Contra) {
            ui.horizontal_wrapped(|ui| {
                ui.label("Bank Mode:");
                egui::ComboBox::from_id_salt("v_bank_tx_type")
                    .selected_text(self.draft_voucher.bank_tx_type.label())
                    .show_ui(ui, |ui| {
                        for t in BankTransactionType::all() {
                            ui.selectable_value(&mut self.draft_voucher.bank_tx_type, *t, t.label());
                        }
                    });
                ui.label("Instrument / Cheque No:");
                ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.cheque_no).desired_width(110.0));
                if self.draft_voucher.bank_tx_type == BankTransactionType::Cheque {
                    if let Some(bank) = comp.bank_accounts.iter().find(|b| b.id == self.draft_voucher.bank_account_id).or_else(|| comp.bank_accounts.first()) {
                        if !bank.cheque_books.is_empty() && ui.small_button("Auto Next #").clicked() {
                            if let Some(next_no) = next_available_cheque_number(bank, &comp) {
                                self.draft_voucher.cheque_no = next_no.to_string();
                            }
                        }
                        if !self.draft_voucher.cheque_no.trim().is_empty() {
                            match validate_cheque_number(bank, &self.draft_voucher.cheque_no) {
                                ChequeValidationResult::Valid => {}
                                ChequeValidationResult::WarningLast5Leaves { remaining } => {
                                    ui.colored_label(Color32::from_rgb(180, 83, 9), format!("⚠ Cheque leaves getting exhausted ({} left)", remaining));
                                }
                                ChequeValidationResult::WarningLastLeaf => {
                                    ui.colored_label(Color32::from_rgb(180, 83, 9), "⚠ This is the last cheque leaf of this range");
                                }
                                ChequeValidationResult::ErrorOutOfRange(msg) => {
                                    ui.colored_label(Color32::from_rgb(220, 38, 38), format!("✖ {}", msg));
                                }
                            }
                        }
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Narration:");
            ui.add(egui::TextEdit::singleline(&mut self.draft_voucher.narration).desired_width(420.0));
        });
        ui.add_space(6.0);

        // Totals + UPI QR preview for Sales
        ui.horizontal(|ui| {
            egui::Frame::group(ui.style())
                .fill(Color32::WHITE)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(format!("Taxable: ₹ {:.2}", self.draft_voucher.total_taxable));
                    if self.draft_voucher.total_igst > Decimal::ZERO {
                        ui.label(format!("IGST: ₹ {:.2}", self.draft_voucher.total_igst));
                    } else {
                        ui.label(format!(
                            "CGST: ₹ {:.2}  |  SGST: ₹ {:.2}",
                            self.draft_voucher.total_cgst, self.draft_voucher.total_sgst
                        ));
                    }
                    ui.label(
                        RichText::new(format!("Grand Total: ₹ {:.2}", self.draft_voucher.grand_total))
                            .size(16.0)
                            .strong()
                            .color(Color32::from_rgb(14, 92, 148)),
                    );
                    ui.label(
                        RichText::new(amount_in_indian_words(
                            self.draft_voucher.grand_total,
                            &comp.currency_formal_name,
                            &comp.sub_unit,
                        ))
                        .small(),
                    );
                });

            if self.draft_voucher.voucher_type == VoucherType::Sales {
                if let Some(bank) = comp.bank_accounts.first() {
                    if !bank.upi_id.is_empty() {
                        let uri = build_upi_uri(
                            bank,
                            dec_to_f64(self.draft_voucher.grand_total),
                            &self.draft_voucher.voucher_number,
                            "Invoice Payment",
                        );
                        if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                            egui::Frame::group(ui.style())
                                .fill(Color32::WHITE)
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.image((tex.id(), Vec2::splat(88.0)));
                                        ui.label(RichText::new(format!("UPI: {}", bank.upi_id)).small());
                                    });
                                });
                        }
                    }
                }
            }
        });

        if comp.features.bill_wise_entry && !self.draft_voucher.party_ledger_id.is_empty() {
            ui.add_space(6.0);
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                ui.label(RichText::new("Bill-wise Allocations (New Ref / Agst Ref / Advance / On Account)").strong());
                let party_id = self.draft_voucher.party_ledger_id.clone();
                let pending_bills = get_pending_bills_for_ledger(&comp, &party_id, &self.draft_voucher.date);
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("bill_ref_type")
                        .selected_text(self.draft_bill_ref.label())
                        .show_ui(ui, |ui| {
                            for rt in BillReferenceType::all() {
                                ui.selectable_value(&mut self.draft_bill_ref, *rt, rt.label());
                            }
                        });
                    if self.draft_bill_ref == BillReferenceType::AgstRef && !pending_bills.is_empty() {
                        egui::ComboBox::from_id_salt("bill_pending_pick")
                            .selected_text(if self.draft_bill_name.is_empty() { "Pick Pending Bill..." } else { &self.draft_bill_name })
                            .show_ui(ui, |ui| {
                                for pb in &pending_bills {
                                    if ui.selectable_label(self.draft_bill_name == pb.bill_name, format!("{} (Due ₹ {:.2})", pb.bill_name, pb.pending_amount)).clicked() {
                                        self.draft_bill_name = pb.bill_name.clone();
                                        self.draft_bill_amount = format!("{:.2}", pb.pending_amount);
                                    }
                                }
                            });
                    }
                    ui.label("Bill Ref:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_name).desired_width(145.0));
                    ui.label("Credit Days:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_days).desired_width(70.0));
                    ui.label("Amount:");
                    ui.add(egui::TextEdit::singleline(&mut self.draft_bill_amount).desired_width(110.0));
                    if ui.button("+ Add Bill Ref").clicked() {
                        let bname = if self.draft_bill_name.trim().is_empty() {
                            self.draft_voucher.voucher_number.clone()
                        } else {
                            self.draft_bill_name.trim().to_string()
                        };
                        let days: u32 = self.draft_bill_days.trim().parse().unwrap_or(0);
                        let amt: Decimal = self.draft_bill_amount.trim().parse::<f64>().map(dec).unwrap_or(self.draft_voucher.grand_total);
                        let due = chrono::NaiveDate::parse_from_str(&self.draft_voucher.date, "%Y-%m-%d")
                            .map(|d| (d + chrono::Duration::days(days as i64)).format("%Y-%m-%d").to_string())
                            .unwrap_or_else(|_| self.draft_voucher.date.clone());
                        let drcr = match self.draft_voucher.voucher_type {
                            VoucherType::Sales | VoucherType::DebitNote | VoucherType::Payment => DrCr::Dr,
                            _ => DrCr::Cr,
                        };
                        self.draft_voucher.bill_allocations.push(BillAllocation {
                            ledger_id: party_id.clone(),
                            bill_name: bname,
                            reference_type: self.draft_bill_ref,
                            credit_period_days: days,
                            due_date: due,
                            amount: amt,
                            drcr,
                        });
                        self.draft_bill_name.clear();
                        self.draft_bill_amount.clear();
                    }
                });
                let mut remove_idx: Option<usize> = None;
                for (i, ba) in self.draft_voucher.bill_allocations.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} | {} | Due: {} | ₹ {:.2} {}", ba.reference_type.label(), ba.bill_name, ba.due_date, ba.amount, ba.drcr.label()));
                        if ui.small_button("✖").clicked() {
                            remove_idx = Some(i);
                        }
                    });
                }
                if let Some(ri) = remove_idx {
                    self.draft_voucher.bill_allocations.remove(ri);
                }
            });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("✔ Accept & Save Voucher (Ctrl+A)").strong())
                .clicked()
            {
                self.save_draft_voucher();
            }
            if ui.button("🖨 Save & Preview PDF").clicked() {
                self.save_draft_voucher();
                self.navigate(Screen::InvoicePreview);
            }
            if ui.button("Clear / Reset").clicked() {
                self.reset_draft_voucher(self.draft_voucher.voucher_type);
            }
        });
    }

    pub(super) fn draw_day_book(&mut self, ui: &mut Ui) {
        ui.heading("Day Book — All Recorded Vouchers");
        self.draw_saved_views_bar(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label("Excel Export From:");
            let r_db = ui.add(egui::TextEdit::singleline(&mut self.excel_from_date).desired_width(115.0));
            if self.tab_first_input_focus_pending {
                r_db.request_focus();
                self.tab_first_input_focus_pending = false;
            }
            ui.label("To:");
            ui.add(egui::TextEdit::singleline(&mut self.excel_to_date).desired_width(115.0));
            if ui.button("📊 Export Invoices to Excel (.xlsx)").clicked() {
                let comp = self.active_company();
                let out_path = PathBuf::from(&self.export_dir).join(format!(
                    "Invoices_{}_to_{}.xlsx",
                    self.excel_from_date, self.excel_to_date
                ));
                match export_invoices_to_excel(
                    &out_path,
                    comp,
                    &self.excel_from_date,
                    &self.excel_to_date,
                ) {
                    Ok(n) => self.set_status(
                        format!("Exported {} invoices to {}", n, out_path.display()),
                        false,
                    ),
                    Err(e) => self.set_status(e, true),
                }
            }
            if ui.button("📥 Import PDF Invoice -> Journal").clicked() {
                self.navigate(Screen::PdfImport);
            }
        });
        ui.separator();
        let mut action_load: Option<Voucher> = None;
        let mut action_preview: Option<String> = None;
        let mut action_delete: Option<String> = None;

        // Pinned header row
        ui.horizontal(|ui| {
            ui.add_sized([88.0, 20.0], egui::Label::new(RichText::new("Date").strong()));
            ui.add_sized([150.0, 20.0], egui::Label::new(RichText::new("Particulars").strong()));
            ui.add_sized([105.0, 20.0], egui::Label::new(RichText::new("Vch Type").strong()));
            ui.add_sized([115.0, 20.0], egui::Label::new(RichText::new("Vch No.").strong()));
            ui.add_sized([72.0, 20.0], egui::Label::new(RichText::new("Status").strong()));
            ui.add_sized([96.0, 20.0], egui::Label::new(RichText::new("Amount (₹)").strong()));
            ui.add_sized([150.0, 20.0], egui::Label::new(RichText::new("Actions").strong()));
        });
        ui.separator();

        {
            let comp = self.active_company();
            let ledger_names: std::collections::HashMap<&str, &str> = comp
                .ledgers
                .iter()
                .map(|l| (l.id.as_str(), l.name.as_str()))
                .collect();
            let total_rows = comp.vouchers.len();
            let row_height = 24.0;
            egui::ScrollArea::vertical()
                .id_salt("daybook_virtual_scroll")
                .auto_shrink([false, false])
                .show_rows(ui, row_height, total_rows, |ui, row_range| {
                    for idx in row_range {
                        let v = &comp.vouchers[idx];
                        let party = ledger_names
                            .get(v.party_ledger_id.as_str())
                            .copied()
                            .unwrap_or("Journal / Misc");
                        let st = if v.is_cancelled {
                            "Cancelled"
                        } else if v.is_optional {
                            "Optional"
                        } else if v.is_post_dated {
                            "Post-Dated"
                        } else {
                            "Posted"
                        };
                        ui.horizontal(|ui| {
                            ui.add_sized([88.0, row_height], egui::Label::new(&v.date).truncate());
                            ui.add_sized([150.0, row_height], egui::Label::new(party).truncate());
                            ui.add_sized([105.0, row_height], egui::Label::new(v.voucher_type.label()).truncate());
                            ui.add_sized([115.0, row_height], egui::Label::new(&v.voucher_number).truncate());
                            ui.add_sized([72.0, row_height], egui::Label::new(st));
                            ui.add_sized([96.0, row_height], egui::Label::new(format!("{:.2}", v.grand_total)));
                            if ui.small_button("Alter").clicked() {
                                action_load = Some(v.clone());
                            }
                            if ui.small_button("PDF/QR").clicked() {
                                action_preview = Some(v.id.clone());
                            }
                            if ui.small_button("Del").clicked() {
                                action_delete = Some(v.id.clone());
                            }
                        });
                    }
                });
        }

        if let Some(v) = action_load {
            self.editing_voucher_id = Some(v.id.clone());
            self.draft_voucher = v;
            self.navigate(Screen::VoucherEntry);
        }
        if let Some(vid) = action_preview {
            self.preview_voucher_id = Some(vid);
            self.navigate(Screen::InvoicePreview);
        }
        if let Some(vid) = action_delete {
            self.active_company_mut().vouchers.retain(|v| v.id != vid);
            self.persist();
            self.set_status("Voucher deleted", false);
        }
    }

}
