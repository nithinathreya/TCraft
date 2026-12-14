use crate::chrome::erp_secondary_button;
use crate::design_tokens::{format_inr, ErpDesignTokens};
use chrono::{Datelike, NaiveDate};
use egui::{
    Align, Button, Checkbox, Color32, ComboBox, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, Rounding, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};
use rust_decimal::Decimal;

/// 1. Editable Line-Item Table (Sales Quotation, Invoice Details, Purchase RFQ, BOM).
#[derive(Debug, Clone)]
pub struct EditableDocLine {
    pub id: String,
    pub is_section: bool,
    pub is_note: bool,
    pub product: String,
    pub description: String,
    pub qty: Decimal,
    pub unit_price: Decimal,
    pub tax_label: String,
    pub tax_rate_pct: Decimal,
}

impl EditableDocLine {
    pub fn subtotal(&self) -> Decimal {
        if self.is_section || self.is_note {
            Decimal::ZERO
        } else {
            (self.qty * self.unit_price).round_dp(2)
        }
    }

    pub fn tax_amount(&self) -> Decimal {
        if self.is_section || self.is_note {
            Decimal::ZERO
        } else {
            (self.subtotal() * self.tax_rate_pct / Decimal::from(100)).round_dp(2)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineTableAction {
    AddLine,
    AddSection,
    AddNote,
    OpenCatalog,
    DeleteIndex(usize),
    MoveUp(usize),
    Edited,
}

pub fn erp_editable_line_table(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    lines: &mut [EditableDocLine],
    read_only: bool,
) -> Option<LineTableAction> {
    let mut act = None;
    let mut delete_idx = None;
    let mut move_up_idx = None;

    Frame::none()
        .fill(tokens.surface_subtle)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .inner_margin(Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.columns(6, |cols| {
                cols[0].label(RichText::new("Product / Description").strong().size(12.0));
                cols[1].label(RichText::new("Quantity").strong().size(12.0));
                cols[2].label(RichText::new("Unit Price").strong().size(12.0));
                cols[3].label(RichText::new("Taxes").strong().size(12.0));
                cols[4].with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("Subtotal").strong().size(12.0));
                });
                cols[5].label("");
            });
        });

    for (idx, line) in lines.iter_mut().enumerate() {
        Frame::none()
            .fill(if line.is_section {
                tokens.surface_subtle
            } else {
                tokens.surface
            })
            .stroke(Stroke::new(0.5_f32, tokens.border_default))
            .inner_margin(Margin::symmetric(8.0, 5.0))
            .show(ui, |ui| {
                if line.is_section {
                    ui.horizontal(|ui| {
                        if !read_only && ui.small_button("⋮⋮").on_hover_text("Move section up").clicked() && idx > 0 {
                            move_up_idx = Some(idx);
                        }
                        if read_only {
                            ui.label(RichText::new(&line.product).strong());
                        } else if ui
                            .add(TextEdit::singleline(&mut line.product).desired_width(360.0))
                            .changed()
                        {
                            act = Some(LineTableAction::Edited);
                        }
                        if !read_only && ui.small_button("🗑").on_hover_text("Remove section").clicked() {
                            delete_idx = Some(idx);
                        }
                    });
                    return;
                }
                if line.is_note {
                    ui.horizontal(|ui| {
                        if read_only {
                            ui.label(
                                RichText::new(&line.description)
                                    .italics()
                                    .color(tokens.text_secondary),
                            );
                        } else if ui
                            .add(TextEdit::singleline(&mut line.description).desired_width(420.0))
                            .changed()
                        {
                            act = Some(LineTableAction::Edited);
                        }
                        if !read_only && ui.small_button("🗑").on_hover_text("Remove note").clicked() {
                            delete_idx = Some(idx);
                        }
                    });
                    return;
                }

                ui.columns(6, |cols| {
                    cols[0].horizontal(|ui| {
                        if !read_only
                            && ui.small_button("⋮⋮").on_hover_text("Move row up").clicked()
                            && idx > 0
                        {
                            move_up_idx = Some(idx);
                        }
                        ui.vertical(|ui| {
                            if read_only {
                                ui.label(RichText::new(&line.product).strong());
                                if !line.description.is_empty() {
                                    ui.label(
                                        RichText::new(&line.description)
                                            .italics()
                                            .color(tokens.text_muted)
                                            .size(11.5),
                                    );
                                }
                            } else {
                                if ui
                                    .add(TextEdit::singleline(&mut line.product).desired_width(180.0))
                                    .changed()
                                {
                                    act = Some(LineTableAction::Edited);
                                }
                                if ui
                                    .add(
                                        TextEdit::singleline(&mut line.description)
                                            .hint_text("Description...")
                                            .desired_width(180.0),
                                    )
                                    .changed()
                                {
                                    act = Some(LineTableAction::Edited);
                                }
                            }
                        });
                    });

                    let mut qty_s = line.qty.to_string();
                    if cols[1]
                        .add_enabled(!read_only, TextEdit::singleline(&mut qty_s).desired_width(64.0))
                        .changed()
                    {
                        if let Ok(parsed) = qty_s.trim().parse::<Decimal>() {
                            line.qty = parsed.max(Decimal::ZERO);
                            act = Some(LineTableAction::Edited);
                        }
                    }

                    let mut price_s = line.unit_price.to_string();
                    if cols[2]
                        .add_enabled(
                            !read_only,
                            TextEdit::singleline(&mut price_s).desired_width(84.0),
                        )
                        .changed()
                    {
                        if let Ok(parsed) = price_s.trim().parse::<Decimal>() {
                            line.unit_price = parsed.max(Decimal::ZERO);
                            act = Some(LineTableAction::Edited);
                        }
                    }

                    cols[3].horizontal(|ui| {
                        Frame::none()
                            .fill(tokens.neutral_badge.bg)
                            .rounding(Rounding::same(999.0))
                            .inner_margin(Margin::symmetric(7.0, 2.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&line.tax_label)
                                        .color(tokens.neutral_badge.fg)
                                        .size(11.0),
                                );
                            });
                    });

                    cols[4].with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format_inr(line.subtotal())).monospace());
                    });

                    cols[5].with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !read_only
                            && ui.small_button("🗑").on_hover_text("Remove line").clicked()
                        {
                            delete_idx = Some(idx);
                        }
                    });
                });
            });
    }

    if !read_only {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (lbl, action_val) in [
                ("Add a product", LineTableAction::AddLine),
                ("Add a section", LineTableAction::AddSection),
                ("Add a note", LineTableAction::AddNote),
                ("Catalog", LineTableAction::OpenCatalog),
            ] {
                if ui
                    .add(
                        Button::new(RichText::new(lbl).color(tokens.accent_teal))
                            .fill(Color32::TRANSPARENT)
                            .frame(false),
                    )
                    .clicked()
                {
                    act = Some(action_val);
                }
                ui.add_space(8.0);
            }
        });
    }

    if let Some(i) = delete_idx {
        return Some(LineTableAction::DeleteIndex(i));
    }
    if let Some(i) = move_up_idx {
        return Some(LineTableAction::MoveUp(i));
    }
    act
}

/// 2. Collapsible Right-Side PDF Attachment Previewer (Invoice Details).
#[derive(Debug, Clone)]
pub struct PdfPreviewState {
    pub expanded: bool,
    pub current_page: usize,
    pub total_pages: usize,
    pub zoom_pct: u16, // 0 = Auto
    pub document_title: String,
    pub preview_lines: Vec<String>,
}

pub fn erp_pdf_preview_pane(ui: &mut Ui, tokens: &ErpDesignTokens, state: &mut PdfPreviewState) {
    Frame::none()
        .fill(tokens.surface_subtle)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::same(8.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("<<").on_hover_text("Previous page").clicked()
                    && state.current_page > 1
                {
                    state.current_page -= 1;
                }
                ui.label(
                    RichText::new(format!(
                        "{} of {}",
                        state.current_page.max(1),
                        state.total_pages.max(1)
                    ))
                    .monospace()
                    .size(12.0),
                );
                if ui.small_button(">>").on_hover_text("Next page").clicked()
                    && state.current_page < state.total_pages.max(1)
                {
                    state.current_page += 1;
                }

                ui.separator();
                if ui.small_button("-").clicked() {
                    state.zoom_pct = if state.zoom_pct == 0 {
                        90
                    } else {
                        state.zoom_pct.saturating_sub(15).max(50)
                    };
                }
                let zoom_lbl = if state.zoom_pct == 0 {
                    "Auto Zoom".to_string()
                } else {
                    format!("{}%", state.zoom_pct)
                };
                ComboBox::from_id_salt("pdf_zoom_cb")
                    .selected_text(zoom_lbl)
                    .width(92.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.zoom_pct, 0, "Auto Zoom");
                        ui.selectable_value(&mut state.zoom_pct, 75, "75%");
                        ui.selectable_value(&mut state.zoom_pct, 100, "100%");
                        ui.selectable_value(&mut state.zoom_pct, 125, "125%");
                    });
                if ui.small_button("+").clicked() {
                    state.zoom_pct = if state.zoom_pct == 0 {
                        110
                    } else {
                        (state.zoom_pct + 15).min(200)
                    };
                }

                if ui.small_button("✕").on_hover_text("Collapse PDF Preview").clicked() {
                    state.expanded = false;
                }
            });

            ui.add_space(8.0);
            ScrollArea::vertical().id_salt("pdf_page_scroll").show(ui, |ui| {
                Frame::none()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0_f32, tokens.border_default))
                    .inner_margin(Margin::same(18.0))
                    .show(ui, |ui| {
                        ui.set_min_height(320.0);
                        ui.label(
                            RichText::new(&state.document_title)
                                .strong()
                                .size(15.0)
                                .color(Color32::from_rgb(33, 37, 41)),
                        );
                        ui.separator();
                        let font_sz = if state.zoom_pct == 0 {
                            11.5
                        } else {
                            (11.5 * state.zoom_pct as f32 / 100.0).clamp(8.0, 20.0)
                        };
                        for line in &state.preview_lines {
                            ui.label(
                                RichText::new(line)
                                    .monospace()
                                    .size(font_sz)
                                    .color(Color32::from_rgb(55, 65, 81)),
                            );
                        }
                    });
            });
        });
}

/// 3. Monthly Calendar Grid + Right Mini-Sidebar (Task Calendar / Time Off).
#[derive(Debug, Clone)]
pub struct CalendarEventItem {
    pub id: String,
    pub date: NaiveDate,
    pub title: String,
    pub stage: String,
}

#[derive(Debug, Clone)]
pub struct CalendarViewState {
    pub year: i32,
    pub month: u32,
    pub selected_day: NaiveDate,
    pub granularity: String, // "Month", "Week", "Day"
    pub show_sidebar: bool,
    pub stage_filters: Vec<(String, bool)>,
}

pub fn erp_calendar_view(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    state: &mut CalendarViewState,
    events: &[CalendarEventItem],
) -> Option<String> {
    let mut clicked_event = None;
    let s = tokens.scale;

    // Compact header toolbar
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0 * s, 4.0 * s);
        if erp_secondary_button(ui, tokens, "←").clicked() {
            if state.granularity == "Week" {
                state.selected_day -= chrono::Duration::days(7);
                state.year = state.selected_day.year();
                state.month = state.selected_day.month();
            } else if state.granularity == "Day" {
                state.selected_day -= chrono::Duration::days(1);
                state.year = state.selected_day.year();
                state.month = state.selected_day.month();
            } else if state.month == 1 {
                state.month = 12;
                state.year -= 1;
            } else {
                state.month -= 1;
            }
        }
        if erp_secondary_button(ui, tokens, "→").clicked() {
            if state.granularity == "Week" {
                state.selected_day += chrono::Duration::days(7);
                state.year = state.selected_day.year();
                state.month = state.selected_day.month();
            } else if state.granularity == "Day" {
                state.selected_day += chrono::Duration::days(1);
                state.year = state.selected_day.year();
                state.month = state.selected_day.month();
            } else if state.month == 12 {
                state.month = 1;
                state.year += 1;
            } else {
                state.month += 1;
            }
        }
        ComboBox::from_id_salt(ui.id().with("cal_gran"))
            .selected_text(&state.granularity)
            .width(74.0 * s)
            .show_ui(ui, |ui| {
                for g in ["Month", "Week", "Day"] {
                    ui.selectable_value(&mut state.granularity, g.to_string(), g);
                }
            });
        if erp_secondary_button(ui, tokens, "Today").clicked() {
            let today = chrono::Local::now().date_naive();
            state.selected_day = today;
            state.year = today.year();
            state.month = today.month();
        }
        ui.add_space(6.0 * s);
        let first_of_month = NaiveDate::from_ymd_opt(state.year, state.month.clamp(1, 12), 1)
            .unwrap_or(state.selected_day);
        let title_str = match state.granularity.as_str() {
            "Day" => state.selected_day.format("%a, %d %b %Y").to_string(),
            "Week" => {
                let off = state.selected_day.weekday().num_days_from_sunday() as i64;
                let ws = state.selected_day - chrono::Duration::days(off);
                let we = ws + chrono::Duration::days(6);
                format!("{} – {}", ws.format("%d %b"), we.format("%d %b %Y"))
            }
            _ => first_of_month.format("%B %Y").to_string(),
        };
        ui.label(
            RichText::new(title_str)
                .strong()
                .color(tokens.text_primary)
                .size(13.5 * s),
        );
        ui.add_space(6.0 * s);
        if erp_secondary_button(
            ui,
            tokens,
            if state.show_sidebar {
                "Hide Filters"
            } else {
                "Filters"
            },
        )
        .clicked()
        {
            state.show_sidebar = !state.show_sidebar;
        }
    });

    ui.add_space(4.0 * s);

    // Filter predicate helper
    let stage_enabled = |stage: &str, filters: &[(String, bool)]| -> bool {
        filters
            .iter()
            .find(|(name, _)| name == stage)
            .map(|(_, on)| *on)
            .unwrap_or(true)
    };

    // Compute exact grid geometry so nothing overlaps or leaves dead space
    let total_w = ui.available_width().max(320.0);
    let gap = 8.0 * s;
    let sidebar_w = if state.show_sidebar && total_w > 640.0 {
        168.0 * s
    } else {
        0.0
    };
    let grid_w = (total_w - if sidebar_w > 0.0 { sidebar_w + gap } else { 0.0 }).max(280.0);

    let first = NaiveDate::from_ymd_opt(state.year, state.month.clamp(1, 12), 1)
        .unwrap_or(state.selected_day);
    let days_in_month = {
        let (ny, nm) = if state.month == 12 {
            (state.year + 1, 1)
        } else {
            (state.year, state.month + 1)
        };
        NaiveDate::from_ymd_opt(ny, nm, 1)
            .map(|d| (d - chrono::Duration::days(1)).day())
            .unwrap_or(30)
    };
    let month_offset = first.weekday().num_days_from_sunday() as i64;
    let month_start = first - chrono::Duration::days(month_offset);
    let weeks_in_month = ((month_offset + days_in_month as i64 + 6) / 7).clamp(4, 6) as usize;

    let hdr_h = 20.0 * s;
    let (start_date, num_weeks, cell_h, is_day_mode) = match state.granularity.as_str() {
        "Day" => (state.selected_day, 1usize, 140.0 * s, true),
        "Week" => {
            let off = state.selected_day.weekday().num_days_from_sunday() as i64;
            (
                state.selected_day - chrono::Duration::days(off),
                1usize,
                96.0 * s,
                false,
            )
        }
        _ => (month_start, weeks_in_month, 46.0 * s, false),
    };

    let grid_h = if is_day_mode {
        cell_h
    } else {
        hdr_h + (num_weeks as f32) * cell_h
    };
    let (outer, _) = ui.allocate_exact_size(Vec2::new(total_w, grid_h), Sense::hover());
    let grid_rect = Rect::from_min_size(outer.min, Vec2::new(grid_w, grid_h));
    let painter = ui.painter_at(grid_rect);

    // Outer rounded container background + border
    let rounding = Rounding::same(6.0 * s);
    painter.rect_filled(grid_rect, rounding, tokens.surface);

    let event_pill_colors = |stage: &str| -> (Color32, Color32) {
        let lower = stage.to_lowercase();
        if lower.contains("approved") || lower.contains("event") || lower.contains("done") {
            (tokens.success.bg, tokens.success.fg)
        } else if lower.contains("refused") || lower.contains("cancel") || lower.contains("maint") {
            (tokens.warning.bg, tokens.warning.fg)
        } else if lower.contains("leave") || lower.contains("submitted") || lower.contains("pend") {
            (tokens.info.bg, tokens.info.fg)
        } else {
            (tokens.brand_plum_tint, tokens.brand_plum)
        }
    };

    if is_day_mode {
        let mut day_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(grid_rect.shrink(8.0 * s))
                .layout(Layout::top_down(Align::LEFT)),
        );
        day_ui.label(
            RichText::new(state.selected_day.format("%A, %d %B %Y").to_string())
                .strong()
                .color(tokens.text_primary)
                .size(13.0 * s),
        );
        day_ui.add_space(4.0 * s);
        let day_events: Vec<&CalendarEventItem> = events
            .iter()
            .filter(|e| e.date == state.selected_day && stage_enabled(&e.stage, &state.stage_filters))
            .collect();
        if day_events.is_empty() {
            day_ui.label(
                RichText::new("No events scheduled for this day.")
                    .color(tokens.text_muted)
                    .size(12.0 * s),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt(ui.id().with("cal_day_scroll"))
                .show(&mut day_ui, |ui| {
                    for ev in day_events {
                        let (bg, fg) = event_pill_colors(&ev.stage);
                        let resp = ui.add(
                            Button::new(
                                RichText::new(format!("{}  [{}]", ev.title, ev.stage))
                                    .size(11.5 * s)
                                    .color(fg),
                            )
                            .fill(bg)
                            .stroke(Stroke::NONE)
                            .rounding(Rounding::same(4.0 * s)),
                        );
                        if resp.clicked() {
                            clicked_event = Some(ev.id.clone());
                        }
                    }
                });
        }
    } else {
        // Header strip (SUN..SAT)
        let col_w = grid_w / 7.0;
        let hdr_rect = Rect::from_min_size(grid_rect.min, Vec2::new(grid_w, hdr_h));
        painter.rect_filled(hdr_rect, Rounding { nw: 6.0 * s, ne: 6.0 * s, sw: 0.0, se: 0.0 }, tokens.surface_subtle);
        let days_hdr = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
        for (i, d) in days_hdr.iter().enumerate() {
            let cx = grid_rect.min.x + (i as f32 + 0.5) * col_w;
            let cy = grid_rect.min.y + hdr_h * 0.5;
            painter.text(
                Pos2::new(cx, cy),
                egui::Align2::CENTER_CENTER,
                *d,
                FontId::proportional(10.0 * s),
                tokens.text_muted,
            );
        }
        // Horizontal separator below header
        painter.line_segment(
            [
                Pos2::new(grid_rect.min.x, grid_rect.min.y + hdr_h),
                Pos2::new(grid_rect.max.x, grid_rect.min.y + hdr_h),
            ],
            Stroke::new(0.75_f32, tokens.border_default),
        );

        let max_pills = if num_weeks == 1 { 4 } else { 2 };
        let pill_h = 13.5 * s;
        let pill_gap = 2.0 * s;

        for week in 0..num_weeks {
            let row_y = grid_rect.min.y + hdr_h + (week as f32) * cell_h;
            let row_start = start_date + chrono::Duration::days((week * 7) as i64);

            for dow in 0..7usize {
                let day = row_start + chrono::Duration::days(dow as i64);
                let cell_x = grid_rect.min.x + (dow as f32) * col_w;
                let cell_rect = Rect::from_min_size(Pos2::new(cell_x, row_y), Vec2::new(col_w, cell_h));
                let is_weekend = dow == 0 || dow == 6;
                let is_selected = day == state.selected_day;
                let in_month = day.month() == state.month && day.year() == state.year;

                // Cell fill
                let bg = if is_selected {
                    tokens.brand_plum_tint
                } else if is_weekend {
                    tokens.surface_subtle
                } else {
                    tokens.surface
                };
                painter.rect_filled(cell_rect, Rounding::ZERO, bg);

                // Seamless hairline cell borders (right & bottom only)
                if dow < 6 {
                    painter.line_segment(
                        [cell_rect.right_top(), cell_rect.right_bottom()],
                        Stroke::new(0.5_f32, tokens.border_subtle),
                    );
                }
                if week + 1 < num_weeks {
                    painter.line_segment(
                        [cell_rect.left_bottom(), cell_rect.right_bottom()],
                        Stroke::new(0.5_f32, tokens.border_subtle),
                    );
                }

                // Make cell clickable to select day
                let cell_resp = ui.interact(
                    cell_rect,
                    ui.id().with(("cal_cell", day.num_days_from_ce())),
                    Sense::click(),
                );
                if cell_resp.clicked() {
                    state.selected_day = day;
                }

                // Week number label on Sunday (subtle top-left)
                if dow == 0 {
                    painter.text(
                        Pos2::new(cell_rect.min.x + 4.0 * s, cell_rect.min.y + 8.0 * s),
                        egui::Align2::LEFT_CENTER,
                        format!("W{}", day.iso_week().week()),
                        FontId::monospace(8.5 * s),
                        tokens.text_muted,
                    );
                }

                // Day number (top-right, with plum pill badge on selected day)
                let num_center = Pos2::new(cell_rect.max.x - 11.0 * s, cell_rect.min.y + 9.0 * s);
                if is_selected {
                    painter.circle_filled(num_center, 8.0 * s, tokens.brand_plum);
                    painter.text(
                        num_center,
                        egui::Align2::CENTER_CENTER,
                        day.day().to_string(),
                        FontId::proportional(10.0 * s),
                        Color32::WHITE,
                    );
                } else {
                    let num_col = if in_month || num_weeks == 1 {
                        tokens.text_primary
                    } else {
                        tokens.text_muted
                    };
                    painter.text(
                        num_center,
                        egui::Align2::CENTER_CENTER,
                        day.day().to_string(),
                        FontId::proportional(10.5 * s),
                        num_col,
                    );
                }

                // Event pills clipped strictly inside this cell
                let day_events: Vec<&CalendarEventItem> = events
                    .iter()
                    .filter(|e| e.date == day && stage_enabled(&e.stage, &state.stage_filters))
                    .collect();

                let pill_painter = ui.painter_at(cell_rect.shrink(1.0));
                let inner_x = cell_rect.min.x + 3.0 * s;
                let inner_w = (cell_rect.width() - 6.0 * s).max(16.0);
                let mut py = cell_rect.min.y + 18.0 * s;
                let max_chars = ((inner_w / (5.6 * s)).floor() as usize).max(4);

                for ev in day_events.iter().take(max_pills) {
                    if py + pill_h > cell_rect.max.y - 2.0 * s {
                        break;
                    }
                    let pill_rect = Rect::from_min_size(Pos2::new(inner_x, py), Vec2::new(inner_w, pill_h));
                    let (pbg, pfg) = event_pill_colors(&ev.stage);
                    pill_painter.rect_filled(pill_rect, Rounding::same(2.5 * s), pbg);
                    let display_title: String = if ev.title.chars().count() > max_chars {
                        let mut t: String = ev.title.chars().take(max_chars.saturating_sub(1)).collect();
                        t.push('…');
                        t
                    } else {
                        ev.title.clone()
                    };
                    pill_painter.text(
                        Pos2::new(pill_rect.min.x + 3.0 * s, pill_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        display_title,
                        FontId::proportional(9.5 * s),
                        pfg,
                    );
                    let ev_resp = ui
                        .interact(
                            pill_rect,
                            ui.id().with(("cal_ev", &ev.id, day.num_days_from_ce())),
                            Sense::click(),
                        )
                        .on_hover_text(format!("{} — {}", ev.title, ev.stage));
                    if ev_resp.clicked() {
                        clicked_event = Some(ev.id.clone());
                        state.selected_day = day;
                    }
                    py += pill_h + pill_gap;
                }

                if day_events.len() > max_pills && py <= cell_rect.max.y - 2.0 * s {
                    let rem = day_events.len() - max_pills;
                    let tip = day_events
                        .iter()
                        .map(|e| format!("• {} ({})", e.title, e.stage))
                        .collect::<Vec<_>>()
                        .join("\n");
                    pill_painter.text(
                        Pos2::new(inner_x + 2.0 * s, (py + 5.0 * s).min(cell_rect.max.y - 5.0 * s)),
                        egui::Align2::LEFT_CENTER,
                        format!("+{} more", rem),
                        FontId::proportional(8.5 * s),
                        tokens.text_muted,
                    );
                    let _ = cell_resp.on_hover_text(tip);
                } else if !day_events.is_empty() {
                    let tip = day_events
                        .iter()
                        .map(|e| format!("• {} ({})", e.title, e.stage))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let _ = cell_resp.on_hover_text(tip);
                }
            }
        }
    }

    // Crisp outer border over the entire grid
    painter.rect_stroke(grid_rect, rounding, Stroke::new(1.0_f32, tokens.border_default));

    // Compact right filter sidebar matching exact grid height
    if sidebar_w > 0.0 {
        let side_rect = Rect::from_min_size(
            Pos2::new(outer.min.x + grid_w + gap, outer.min.y),
            Vec2::new(sidebar_w, grid_h),
        );
        let mut side_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(side_rect)
                .layout(Layout::top_down(Align::LEFT)),
        );
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(rounding)
            .inner_margin(Margin::same(8.0 * s))
            .show(&mut side_ui, |ui| {
                ui.set_min_height((grid_h - 16.0 * s).max(0.0));
                ui.label(
                    RichText::new(state.selected_day.format("%d %b %Y").to_string())
                        .strong()
                        .color(tokens.text_primary)
                        .size(12.0 * s),
                );
                ui.add_space(4.0 * s);
                ui.label(
                    RichText::new("FILTERS")
                        .color(tokens.text_muted)
                        .strong()
                        .size(9.5 * s),
                );
                for (stage_name, checked) in &mut state.stage_filters {
                    let cnt = events.iter().filter(|e| &e.stage == stage_name).count();
                    ui.add(Checkbox::new(
                        checked,
                        RichText::new(format!("{} ({})", stage_name, cnt)).size(11.5 * s),
                    ));
                }
                ui.add_space(6.0 * s);
                ui.separator();
                let sel_events: Vec<&CalendarEventItem> = events
                    .iter()
                    .filter(|e| {
                        e.date == state.selected_day
                            && stage_enabled(&e.stage, &state.stage_filters)
                    })
                    .collect();
                ui.label(
                    RichText::new(format!("SELECTED DAY ({})", sel_events.len()))
                        .color(tokens.text_muted)
                        .strong()
                        .size(9.5 * s),
                );
                if sel_events.is_empty() {
                    ui.label(
                        RichText::new("No events")
                            .color(tokens.text_muted)
                            .size(11.0 * s),
                    );
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt(ui.id().with("cal_sel_scroll"))
                        .max_height((grid_h - 140.0 * s).max(40.0))
                        .show(ui, |ui| {
                            for ev in sel_events {
                                ui.label(
                                    RichText::new(format!("• {}", ev.title))
                                        .color(tokens.text_primary)
                                        .size(10.5 * s),
                                )
                                .on_hover_text(&ev.stage);
                            }
                        });
                }
            });
    }

    clicked_event
}

/// 4. Interactive Pivot Table (Invoice Analysis Pivot Mode).
pub fn erp_pivot_table(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    col_headers: &[&str],
    rows: &[(&str, Vec<Decimal>)],
) {
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::same(8.0))
        .show(ui, |ui| {
            let ncols = col_headers.len() + 2;
            egui::Grid::new("erp_pivot_grid")
                .striped(true)
                .num_columns(ncols)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Group").strong());
                    for h in col_headers {
                        ui.label(RichText::new(*h).strong());
                    }
                    ui.label(RichText::new("Total").strong());
                    ui.end_row();

                    for (label, vals) in rows {
                        ui.label(RichText::new(format!("▸ {}", label)).color(tokens.text_primary));
                        let mut sum = Decimal::ZERO;
                        for v in vals {
                            sum += *v;
                            ui.label(RichText::new(format_inr(*v)).monospace());
                        }
                        ui.label(RichText::new(format_inr(sum)).monospace().strong());
                        ui.end_row();
                    }
                });
        });
}

/// 5. Blue TreeMap Card (Sales Dashboard `Top Categories`).
pub fn erp_treemap_card(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    title: &str,
    items: &[(&str, f32)],
    height: f32,
) {
    tokens.kanban_card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(title)
                .color(tokens.accent_teal)
                .strong()
                .size(14.0 * tokens.scale),
        );
        ui.add_space(6.0);
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width().max(120.0), height), Sense::hover());
        let total: f32 = items.iter().map(|(_, v)| *v).sum::<f32>().max(1.0);
        let mut x = rect.left();
        for (idx, (lbl, val)) in items.iter().enumerate() {
            let w = rect.width() * (*val / total);
            let tile = Rect::from_min_size(
                Pos2::new(x, rect.top()),
                Vec2::new((w - 2.0).max(2.0), rect.height()),
            );
            let alpha = 235u8.saturating_sub((idx as u8) * 32).max(95);
            let fill = Color32::from_rgba_unmultiplied(
                tokens.chart_blue.r(),
                tokens.chart_blue.g(),
                tokens.chart_blue.b(),
                alpha,
            );
            ui.painter().rect_filled(tile, Rounding::same(3.0), fill);
            if w > 52.0 {
                ui.painter().text(
                    tile.center(),
                    egui::Align2::CENTER_CENTER,
                    *lbl,
                    egui::FontId::proportional(11.5 * tokens.scale),
                    Color32::WHITE,
                );
            }
            x += w;
        }
    });
}
