use crate::theme_engine::ThemeConfig;
use egui::{Align2, Color32, Context, RichText, Stroke, Ui, Vec2};

/// Resolved color & sizing tokens derived from `ThemeConfig` for consistent UI rendering.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct UiPalette {
    pub panel: Color32,
    pub card: Color32,
    pub primary: Color32,
    pub accent: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub font_scale: f32,
    pub content_scale: f32,
    pub body_font_size: f32,
    pub heading_font_size: f32,
    pub card_margin: f32,
    pub grid_spacing: [f32; 2],
    pub input_height: f32,
    pub input_width: f32,
    pub button_height: f32,
}

impl UiPalette {
    /// Scales a base textbox width proportionally with the active UI/Font size.
    #[allow(dead_code)]
    pub fn text_width(&self, base_px: f32) -> f32 {
        let scale = self.content_scale.max(self.font_scale).clamp(0.85, 1.50);
        (base_px * scale).round()
    }

    pub fn from_theme(cfg: &ThemeConfig, ctx_text: Color32) -> Self {
        let fscale = cfg.font_scale.clamp(0.75, 1.60);
        let cscale = cfg.content_scale.clamp(0.75, 1.50);
        let body_px = 13.5 * fscale;
        let min_ctrl_h = body_px + 10.0;
        Self {
            panel: cfg.panel_c32(),
            card: cfg.card_c32(),
            primary: cfg.primary_c32(),
            accent: cfg.accent_c32(),
            border: cfg.border_c32(),
            text: ctx_text,
            muted: cfg.muted_text_c32(),
            success: Color32::from_rgb(21, 128, 61),
            danger: Color32::from_rgb(220, 38, 38),
            warning: Color32::from_rgb(180, 83, 9),
            font_scale: fscale,
            content_scale: cscale,
            body_font_size: body_px,
            heading_font_size: 19.0 * fscale,
            card_margin: (12.0 * cscale).clamp(6.0, 22.0),
            grid_spacing: [(12.0 * cscale).clamp(6.0, 20.0), (6.0 * cscale).clamp(3.0, 12.0)],
            input_height: (cfg.input_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0),
            input_width: (cfg.input_width * cscale).clamp(120.0, 540.0),
            button_height: (cfg.button_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0),
        }
    }
}

/// Renders a standardized bordered section card with consistent inner margin and header.
#[allow(dead_code)]
pub fn section_card<R>(
    ui: &mut Ui,
    palette: &UiPalette,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::Frame::group(ui.style())
        .fill(palette.card)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .inner_margin(palette.card_margin)
        .show(ui, |ui| {
            if !title.is_empty() {
                ui.label(RichText::new(title).strong().color(palette.primary));
                ui.separator();
            }
            add_contents(ui)
        })
        .inner
}

/// Renders a screen-safe modal window with a bounded scrollable body so it never overflows the viewport.
pub fn scrollable_modal(
    ctx: &Context,
    title: &str,
    open: &mut bool,
    anchor: Align2,
    offset: [f32; 2],
    width: f32,
    max_body_height: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let screen = ctx.screen_rect();
    let screen_w = screen.width().max(640.0);
    let screen_h = screen.height().max(480.0);
    let safe_w = width.min((screen_w - 48.0).max(320.0));
    let safe_h = max_body_height.min((screen_h - 140.0).max(220.0));
    egui::Window::new(title)
        .open(open)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(safe_w, safe_h))
        .anchor(anchor, offset)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .max_height(safe_h - 16.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    add_contents(ui);
                });
        });
}

/// Renders a single-line TextEdit with uniform content-aware sizing and placeholder hint.
pub fn sized_textbox(
    ui: &mut Ui,
    text: &mut String,
    palette: &UiPalette,
    base_width: f32,
    hint: &str,
) -> egui::Response {
    let w = palette.text_width(base_width);
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(w)
            .min_size(Vec2::new(w, palette.input_height))
            .hint_text(hint),
    )
}

/// Renders a single-line TextEdit with uniform sizing and optional automatic focus request.
pub fn focused_textbox(
    ui: &mut Ui,
    text: &mut String,
    width: f32,
    hint: &str,
    focus_pending: &mut bool,
) -> egui::Response {
    let resp = ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(width)
            .hint_text(hint),
    );
    if *focus_pending {
        resp.request_focus();
        *focus_pending = false;
    }
    resp
}

/// Renders a standardized primary CTA button.
#[allow(dead_code)]
pub fn primary_button(ui: &mut Ui, palette: &UiPalette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(palette.primary)
            .min_size(Vec2::new(0.0, palette.button_height)),
    )
}

/// Renders a standardized 2-column form grid.
#[allow(dead_code)]
pub fn form_grid<R>(id: &str, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, add_contents)
        .inner
}
