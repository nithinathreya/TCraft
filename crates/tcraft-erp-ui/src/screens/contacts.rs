use crate::chrome::{erp_avatar_square, erp_status_pill};
use crate::design_tokens::{format_inr, ErpDesignTokens};
use crate::form_chatter::{erp_chatter_panel, erp_form_tabs, erp_two_pane_form, ChatterAction, ChatterEntry, ChatterState};
use egui::{Align, Layout, RichText, ScrollArea, Sense, Ui};
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct ContactCardRecord {
    pub id: String,
    pub name: String,
    pub email: String,
    pub location: String,
    pub tag: String,
    pub invoice_count: u32,
    pub sales_count: u32,
    pub total_invoiced: Decimal,
    pub is_company: bool,
}

/// 5-column Grid Kanban with top-right square avatar, email/location, green tag & icon counters.
pub fn draw_contact_overview(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    contacts: &[ContactCardRecord],
) -> Option<String> {
    let mut open_id = None;
    let cols = ((ui.available_width() / (250.0 * tokens.scale)).floor() as usize).clamp(2, 5);

    ScrollArea::vertical()
        .id_salt("contacts_kanban_scroll")
        .show(ui, |ui| {
            for chunk in contacts.chunks(cols) {
                ui.columns(cols, |columns| {
                    for (i, c) in chunk.iter().enumerate() {
                        let resp = tokens
                            .kanban_card_frame()
                            .show(&mut columns[i], |ui| {
                                ui.horizontal_top(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&c.name)
                                                .strong()
                                                .size(13.5 * tokens.scale),
                                        );
                                        ui.label(
                                            RichText::new(format!("✉ {}", c.email))
                                                .color(tokens.text_secondary)
                                                .size(11.5),
                                        );
                                        ui.label(
                                            RichText::new(format!("📍 {}", c.location))
                                                .color(tokens.text_muted)
                                                .size(11.5),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                        erp_avatar_square(ui, &c.name, 38.0 * tokens.scale, false);
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    if !c.tag.is_empty() {
                                        erp_status_pill(ui, tokens, &c.tag, tokens.success);
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!("🛒 {}", c.sales_count))
                                                .monospace()
                                                .color(tokens.text_muted)
                                                .size(11.5),
                                        );
                                        ui.label(
                                            RichText::new(format!("📄 {}", c.invoice_count))
                                                .monospace()
                                                .color(tokens.text_muted)
                                                .size(11.5),
                                        );
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            open_id = Some(c.id.clone());
                        }
                    }
                });
                ui.add_space(10.0 * tokens.scale);
            }
        });
    open_id
}

/// Contact Details Form Sheet + 4 Smart-button compatible layout + Right Chatter.
pub fn draw_contact_detail(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    contact: &mut ContactCardRecord,
    active_tab: &mut usize,
    chatter: &mut ChatterState,
    entries: &[ChatterEntry],
) -> Option<ChatterAction> {
    let mut chatter_action = None;
    erp_two_pane_form(
        ui,
        tokens,
        true,
        |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut contact.is_company, false, "Individual");
                        ui.radio_value(&mut contact.is_company, true, "Company");
                    });
                    ui.label(
                        RichText::new(&contact.name)
                            .strong()
                            .size(20.0 * tokens.scale),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    erp_avatar_square(ui, &contact.name, 56.0 * tokens.scale, false);
                });
            });
            ui.add_space(12.0);
            egui::Grid::new("contact_detail_grid")
                .num_columns(2)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Address").color(tokens.text_secondary));
                    ui.text_edit_singleline(&mut contact.location);
                    ui.end_row();
                    ui.label(RichText::new("Email").color(tokens.text_secondary));
                    ui.text_edit_singleline(&mut contact.email);
                    ui.end_row();
                    ui.label(RichText::new("Total Invoiced").color(tokens.text_secondary));
                    ui.label(
                        RichText::new(format_inr(contact.total_invoiced))
                            .monospace()
                            .strong(),
                    );
                    ui.end_row();
                });
            ui.add_space(14.0);
            erp_form_tabs(
                ui,
                tokens,
                &[
                    "Contacts & Addresses",
                    "Sales & Purchase",
                    "Accounting",
                    "Internal Notes",
                ],
                active_tab,
            );
        },
        |ui| {
            chatter_action = erp_chatter_panel(ui, tokens, chatter, entries);
        },
    );
    chatter_action
}
