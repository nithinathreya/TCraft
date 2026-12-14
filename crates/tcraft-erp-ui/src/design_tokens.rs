use egui::{
    Color32, FontFamily, FontId, Frame, Margin, Rounding, Shadow, Stroke, TextStyle, Ui, Visuals,
};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticTone {
    pub fg: Color32,
    pub bg: Color32,
    pub border: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Success,
    Warning,
    Danger,
    Info,
    Neutral,
    Accent,
    Plum,
}

/// 4 px spatial rhythm constants (base 1.0x).
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
}

/// Standard rounding radii for ERP surfaces and controls.
pub mod radius {
    use egui::Rounding;

    pub const XS: Rounding = Rounding { nw: 4.0, ne: 4.0, sw: 4.0, se: 4.0 };
    pub const SM: Rounding = Rounding { nw: 6.0, ne: 6.0, sw: 6.0, se: 6.0 };
    pub const MD: Rounding = Rounding { nw: 10.0, ne: 10.0, sw: 10.0, se: 10.0 };
    pub const LG: Rounding = Rounding { nw: 12.0, ne: 12.0, sw: 12.0, se: 12.0 };
    pub const PILL: Rounding = Rounding { nw: 999.0, ne: 999.0, sw: 999.0, se: 999.0 };
}

#[derive(Debug, Clone, Copy)]
pub struct ErpDesignTokens {
    pub dark: bool,
    pub brand_plum: Color32,
    pub brand_plum_hover: Color32,
    pub brand_plum_tint: Color32,
    pub accent_teal: Color32,
    pub accent_teal_tint: Color32,
    pub chart_blue: Color32,
    pub sidebar_blue_tint: Color32,
    pub canvas: Color32,
    pub surface: Color32,
    pub surface_subtle: Color32,
    pub surface_elevated: Color32,
    pub border_subtle: Color32,
    pub border_default: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub success: SemanticTone,
    pub warning: SemanticTone,
    pub danger: SemanticTone,
    pub info: SemanticTone,
    pub neutral_badge: SemanticTone,
    pub kpi_peach: SemanticTone,
    pub kpi_lavender: SemanticTone,
    pub kpi_cyan: SemanticTone,
    pub scale: f32,
}

impl ErpDesignTokens {
    pub fn from_host(dark: bool, scale: f32) -> Self {
        let scale = scale.clamp(0.85, 1.35);
        if dark {
            Self::erp_dark(scale)
        } else {
            Self::erp_light(scale)
        }
    }

    pub fn erp_light(scale: f32) -> Self {
        Self {
            dark: false,
            brand_plum: Color32::from_rgb(113, 75, 103),        // #714B67
            brand_plum_hover: Color32::from_rgb(93, 61, 85),    // #5D3D55
            brand_plum_tint: Color32::from_rgb(243, 236, 241),  // #F3ECF1
            accent_teal: Color32::from_rgb(1, 126, 132),        // #017E84
            accent_teal_tint: Color32::from_rgb(230, 244, 245), // #E6F4F5
            chart_blue: Color32::from_rgb(54, 162, 235),        // #36A2EB
            sidebar_blue_tint: Color32::from_rgb(230, 244, 254),// #E6F4FE
            canvas: Color32::from_rgb(248, 249, 250),           // #F8F9FA
            surface: Color32::WHITE,                            // #FFFFFF
            surface_subtle: Color32::from_rgb(241, 243, 245),   // #F1F3F5
            surface_elevated: Color32::WHITE,
            border_subtle: Color32::from_rgb(233, 236, 239),    // #E9ECEF
            border_default: Color32::from_rgb(222, 226, 230),   // #DEE2E6
            border_strong: Color32::from_rgb(173, 181, 189),    // #ADB5BD
            text_primary: Color32::from_rgb(33, 37, 41),        // #212529
            text_secondary: Color32::from_rgb(73, 80, 87),      // #495057
            text_muted: Color32::from_rgb(108, 117, 125),       // #6C757D
            success: SemanticTone {
                fg: Color32::from_rgb(21, 128, 61),
                bg: Color32::from_rgb(220, 252, 231),
                border: Color32::from_rgb(187, 247, 208),
            },
            warning: SemanticTone {
                fg: Color32::from_rgb(180, 83, 9),
                bg: Color32::from_rgb(254, 243, 199),
                border: Color32::from_rgb(253, 230, 138),
            },
            danger: SemanticTone {
                fg: Color32::from_rgb(185, 28, 28),
                bg: Color32::from_rgb(254, 226, 226),
                border: Color32::from_rgb(254, 202, 202),
            },
            info: SemanticTone {
                fg: Color32::from_rgb(1, 108, 114),
                bg: Color32::from_rgb(230, 244, 245),
                border: Color32::from_rgb(178, 235, 242),
            },
            neutral_badge: SemanticTone {
                fg: Color32::from_rgb(73, 80, 87),
                bg: Color32::from_rgb(233, 236, 239),
                border: Color32::from_rgb(222, 226, 230),
            },
            kpi_peach: SemanticTone {
                fg: Color32::from_rgb(194, 65, 12),
                bg: Color32::from_rgb(255, 240, 230),
                border: Color32::from_rgb(254, 215, 170),
            },
            kpi_lavender: SemanticTone {
                fg: Color32::from_rgb(113, 75, 103),
                bg: Color32::from_rgb(243, 232, 255),
                border: Color32::from_rgb(233, 213, 255),
            },
            kpi_cyan: SemanticTone {
                fg: Color32::from_rgb(1, 108, 114),
                bg: Color32::from_rgb(224, 247, 250),
                border: Color32::from_rgb(178, 235, 242),
            },
            scale,
        }
    }

    pub fn erp_dark(scale: f32) -> Self {
        Self {
            dark: true,
            brand_plum: Color32::from_rgb(157, 107, 144),
            brand_plum_hover: Color32::from_rgb(176, 125, 163),
            brand_plum_tint: Color32::from_rgb(45, 32, 43),
            accent_teal: Color32::from_rgb(45, 212, 191),
            accent_teal_tint: Color32::from_rgb(17, 45, 48),
            chart_blue: Color32::from_rgb(96, 165, 250),
            sidebar_blue_tint: Color32::from_rgb(22, 44, 64),
            canvas: Color32::from_rgb(15, 18, 22),
            surface: Color32::from_rgb(23, 27, 33),
            surface_subtle: Color32::from_rgb(30, 36, 44),
            surface_elevated: Color32::from_rgb(33, 38, 45),
            border_subtle: Color32::from_rgb(38, 44, 54),
            border_default: Color32::from_rgb(45, 51, 59),
            border_strong: Color32::from_rgb(72, 81, 92),
            text_primary: Color32::from_rgb(240, 244, 248),
            text_secondary: Color32::from_rgb(176, 186, 197),
            text_muted: Color32::from_rgb(139, 148, 158),
            success: SemanticTone {
                fg: Color32::from_rgb(74, 222, 128),
                bg: Color32::from_rgb(15, 41, 30),
                border: Color32::from_rgb(22, 101, 52),
            },
            warning: SemanticTone {
                fg: Color32::from_rgb(251, 191, 36),
                bg: Color32::from_rgb(43, 33, 11),
                border: Color32::from_rgb(146, 64, 14),
            },
            danger: SemanticTone {
                fg: Color32::from_rgb(248, 113, 113),
                bg: Color32::from_rgb(46, 20, 24),
                border: Color32::from_rgb(153, 27, 27),
            },
            info: SemanticTone {
                fg: Color32::from_rgb(45, 212, 191),
                bg: Color32::from_rgb(17, 45, 48),
                border: Color32::from_rgb(17, 94, 89),
            },
            neutral_badge: SemanticTone {
                fg: Color32::from_rgb(176, 186, 197),
                bg: Color32::from_rgb(38, 44, 54),
                border: Color32::from_rgb(55, 65, 81),
            },
            kpi_peach: SemanticTone {
                fg: Color32::from_rgb(251, 146, 60),
                bg: Color32::from_rgb(46, 30, 22),
                border: Color32::from_rgb(124, 45, 18),
            },
            kpi_lavender: SemanticTone {
                fg: Color32::from_rgb(216, 180, 254),
                bg: Color32::from_rgb(38, 27, 46),
                border: Color32::from_rgb(107, 33, 168),
            },
            kpi_cyan: SemanticTone {
                fg: Color32::from_rgb(45, 212, 191),
                bg: Color32::from_rgb(18, 42, 48),
                border: Color32::from_rgb(17, 94, 89),
            },
            scale,
        }
    }

    pub fn tone(&self, tone: BadgeTone) -> SemanticTone {
        match tone {
            BadgeTone::Success => self.success,
            BadgeTone::Warning => self.warning,
            BadgeTone::Danger => self.danger,
            BadgeTone::Info => self.info,
            BadgeTone::Accent | BadgeTone::Plum => SemanticTone {
                fg: self.brand_plum,
                bg: self.brand_plum_tint,
                border: self.brand_plum,
            },
            BadgeTone::Neutral => self.neutral_badge,
        }
    }

    pub fn font_kpi(&self) -> FontId {
        FontId::new(22.0 * self.scale, FontFamily::Monospace)
    }

    pub fn font_title(&self) -> FontId {
        FontId::new(18.0 * self.scale, FontFamily::Proportional)
    }

    pub fn font_section(&self) -> FontId {
        FontId::new(14.5 * self.scale, FontFamily::Proportional)
    }

    pub fn font_body(&self) -> FontId {
        FontId::new(13.5 * self.scale, FontFamily::Proportional)
    }

    pub fn font_label(&self) -> FontId {
        FontId::new(12.0 * self.scale, FontFamily::Proportional)
    }

    pub fn font_caption(&self) -> FontId {
        FontId::new(11.0 * self.scale, FontFamily::Monospace)
    }

    pub fn control_height(&self) -> f32 {
        28.0 * self.scale
    }

    pub fn touch_target_height(&self) -> f32 {
        48.0 * self.scale
    }

    /// Mutates ONLY the current scoped `Ui`'s style — zero leakage to core accounting screens.
    pub fn apply_to_ui(&self, ui: &mut Ui) {
        let style = ui.style_mut();
        let s = self.scale;

        style
            .text_styles
            .insert(TextStyle::Heading, FontId::new(20.0 * s, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.5 * s, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(13.0 * s, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(11.5 * s, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::new(13.0 * s, FontFamily::Monospace));

        style.spacing.item_spacing = egui::vec2(8.0 * s, 8.0 * s);
        style.spacing.button_padding = egui::vec2(12.0 * s, 6.0 * s);
        style.spacing.interact_size = egui::vec2(36.0 * s, 28.0 * s);

        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.panel_fill = self.canvas;
        v.window_fill = self.surface;
        v.window_rounding = Rounding::same(6.0);
        v.window_stroke = Stroke::new(1.0_f32, self.border_default);
        v.extreme_bg_color = self.surface;
        v.faint_bg_color = self.surface_subtle;
        v.override_text_color = Some(self.text_primary);
        v.selection.bg_fill = self.brand_plum_tint;
        v.selection.stroke = Stroke::new(2.0_f32, self.brand_plum);

        let r_btn = Rounding::same(4.0);
        v.widgets.noninteractive.bg_fill = self.surface;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border_default);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        v.widgets.noninteractive.rounding = r_btn;

        v.widgets.inactive.bg_fill = self.surface_subtle;
        v.widgets.inactive.weak_bg_fill = self.surface_subtle;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.border_default);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        v.widgets.inactive.rounding = r_btn;

        v.widgets.hovered.bg_fill = self.surface;
        v.widgets.hovered.weak_bg_fill = self.brand_plum_tint;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.border_strong);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        v.widgets.hovered.rounding = r_btn;

        v.widgets.active.bg_fill = self.brand_plum_tint;
        v.widgets.active.bg_stroke = Stroke::new(2.0_f32, self.brand_plum);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.brand_plum);
        v.widgets.active.rounding = r_btn;

        style.visuals = v;
    }

    pub fn form_sheet_frame(&self) -> Frame {
        Frame::none()
            .fill(self.surface)
            .stroke(Stroke::new(1.0_f32, self.border_default))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::same(20.0 * self.scale))
    }

    pub fn kanban_card_frame(&self) -> Frame {
        Frame::none()
            .fill(self.surface)
            .stroke(Stroke::new(1.0_f32, self.border_default))
            .rounding(Rounding::same(4.0))
            .inner_margin(Margin::same(10.0 * self.scale))
    }

    pub fn card_frame(&self) -> Frame {
        self.form_sheet_frame()
    }

    pub fn subtle_frame(&self) -> Frame {
        Frame::none()
            .fill(self.surface_subtle)
            .stroke(Stroke::new(1.0_f32, self.border_subtle))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::same(12.0 * self.scale))
    }

    pub fn popover_shadow(&self) -> Shadow {
        Shadow {
            offset: egui::vec2(0.0, 6.0),
            blur: 12.0,
            spread: 0.0,
            color: Color32::from_black_alpha(if self.dark { 96 } else { 28 }),
        }
    }

    pub fn modal_frame(&self) -> Frame {
        Frame::none()
            .fill(self.surface)
            .stroke(Stroke::new(1.0_f32, self.border_default))
            .rounding(Rounding::same(6.0))
            .shadow(Shadow {
                offset: egui::vec2(0.0, 8.0),
                blur: 20.0,
                spread: 0.0,
                color: Color32::from_black_alpha(if self.dark { 110 } else { 32 }),
            })
            .inner_margin(Margin::same(16.0 * self.scale))
    }
}

/// Scoped ERP theme wrapper — zero leakage to TCraft's 27 core accounting screens.
pub fn with_erp_theme<R>(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    Frame::none()
        .fill(tokens.canvas)
        .show(ui, |ui| {
            ui.scope(|ui| {
                tokens.apply_to_ui(ui);
                add_contents(ui)
            })
            .inner
        })
        .inner
}

/// Variant of `with_erp_theme` without outer canvas frame (for embedded drawers/tabs).
pub fn with_erp_theme_inline<R>(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope(|ui| {
        tokens.apply_to_ui(ui);
        add_contents(ui)
    })
    .inner
}

/// Deterministic colored avatar palette (amber, teal, navy, blue, slate, plum).
pub fn avatar_color_for_seed(seed: &str) -> Color32 {
    const PALETTE: [Color32; 6] = [
        Color32::from_rgb(230, 126, 34),  // Amber/Orange
        Color32::from_rgb(1, 126, 132),   // ERP Teal
        Color32::from_rgb(44, 62, 80),    // Navy
        Color32::from_rgb(41, 128, 185),  // Blue
        Color32::from_rgb(100, 116, 139), // Slate
        Color32::from_rgb(113, 75, 103),  // Plum
    ];
    let hash = seed
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    PALETTE[hash % PALETTE.len()]
}

/// Formats a `Decimal` in Indian currency notation (`₹14,25,800.00`) for tabular monospace columns.
pub fn format_inr(amount: Decimal) -> String {
    let neg = amount.is_sign_negative();
    let abs = amount.abs().round_dp(2);
    let s = format!("{:.2}", abs);
    let (int_part, frac_part) = s.split_once('.').unwrap_or((&s, "00"));
    let chars: Vec<char> = int_part.chars().collect();
    let formatted_int = if chars.len() <= 3 {
        int_part.to_string()
    } else {
        let last3: String = chars[chars.len() - 3..].iter().collect();
        let rest = &chars[..chars.len() - 3];
        let mut groups = Vec::new();
        let mut i = rest.len();
        while i > 0 {
            let start = i.saturating_sub(2);
            groups.push(rest[start..i].iter().collect::<String>());
            i = start;
        }
        groups.reverse();
        format!("{},{}", groups.join(","), last3)
    };
    if neg {
        format!("-₹{}.{}", formatted_int, frac_part)
    } else {
        format!("₹{}.{}", formatted_int, frac_part)
    }
}

/// WCAG 2.1 relative luminance for an sRGB `Color32`.
pub fn relative_luminance(c: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = (v as f32) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG 2.1 contrast ratio between two opaque colors (1.0 ..= 21.0).
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}
