use crate::design_tokens::{radius, space, ErpDesignTokens};
use egui::{Frame, Margin, Stroke, Ui, Vec2};

/// Archetype 1: Master-Detail Workbench (Left `320 px` searchable list + Right tabbed form).
pub fn erp_master_detail(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    add_master: impl FnOnce(&mut Ui),
    add_detail: impl FnOnce(&mut Ui),
) {
    let master_w = (320.0 * tokens.scale).min((ui.available_width() * 0.36).max(200.0));
    let gap = space::LG * tokens.scale;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(radius::MD)
            .inner_margin(Margin::same(space::MD * tokens.scale))
            .show(ui, |ui| {
                ui.set_width(master_w);
                add_master(ui);
            });
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(radius::MD)
            .inner_margin(Margin::same(space::LG * tokens.scale))
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 4.0).max(240.0));
                add_detail(ui);
            });
    });
}

/// Archetype 2: Document Form with optional right-hand chatter drawer.
pub fn erp_document_layout(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    chatter_open: bool,
    add_form: impl FnOnce(&mut Ui),
    add_chatter: impl FnOnce(&mut Ui),
) {
    if !chatter_open {
        tokens.card_frame().show(ui, |ui| {
            add_form(ui);
        });
        return;
    }
    let gap = space::LG * tokens.scale;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let drawer_w = (340.0 * tokens.scale).min(ui.available_width() * 0.35);
        let form_w = (ui.available_width() - drawer_w - gap).max(280.0);
        tokens.card_frame().show(ui, |ui| {
            ui.set_width(form_w);
            add_form(ui);
        });
        add_chatter(ui);
    });
}

/// Archetype 4: Touch-First Kiosk (`48 px` targets, 65% floor/grid + 35% order/tender).
pub fn erp_kiosk_split(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    add_left_grid: impl FnOnce(&mut Ui),
    add_right_panel: impl FnOnce(&mut Ui),
) {
    let gap = space::LG * tokens.scale;
    let total_w = ui.available_width();
    let left_w = ((total_w - gap) * 0.65).max(300.0);
    let right_w = ((total_w - gap) * 0.35).max(220.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        tokens.card_frame().show(ui, |ui| {
            ui.set_width(left_w - space::XL * tokens.scale);
            ui.spacing_mut().interact_size = Vec2::new(48.0 * tokens.scale, tokens.touch_target_height());
            add_left_grid(ui);
        });
        tokens.card_frame().show(ui, |ui| {
            ui.set_width(right_w - space::XL * tokens.scale);
            ui.spacing_mut().interact_size = Vec2::new(48.0 * tokens.scale, tokens.touch_target_height());
            add_right_panel(ui);
        });
    });
}
