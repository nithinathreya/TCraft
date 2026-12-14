//! TCraft Theme & Rearrangeable Layout Engine
//! Supports built-in presets (TCraft Classic, Frappe Books, Zoho Books, QuickBooks, TCraft-O)
//! plus live rearrangement of panels, Gateway sections, KPI cards, menu columns, and colors.

use eframe::egui::{self, Color32, Context, Rounding, Stroke};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreset {
    TCraftClassic,
    FrappeBooks,
    ZohoBooks,
    QuickBooks,
    TCraftO,
}

impl ThemePreset {
    pub fn all() -> &'static [Self] {
        &[
            Self::TCraftClassic,
            Self::FrappeBooks,
            Self::ZohoBooks,
            Self::QuickBooks,
            Self::TCraftO,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::TCraftClassic => "TCraft Classic",
            Self::FrappeBooks => "Frappe Books",
            Self::ZohoBooks => "TCraft-Z",
            Self::QuickBooks => "TCraft-Q",
            Self::TCraftO => "TCraft-O",
        }
    }

    pub fn tagline(&self) -> &'static str {
        match self {
            Self::TCraftClassic => "Ocean Blue • Right Shortcuts • KPIs First",
            Self::FrappeBooks => "Minimalist Frappe Blue • Left Sidebar • Rounded Cards",
            Self::ZohoBooks => "Blue & Emerald • Left Sidebar • Clean Ledger Grid",
            Self::QuickBooks => "Emerald Green • Left Sidebar • Action-First Dashboard",
            Self::TCraftO => "Plum & Teal • Top/Right Bar • ERP App Layout",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarPosition {
    Left,
    Right,
    Top,
    Hidden,
}

impl SidebarPosition {
    pub fn all() -> &'static [Self] {
        &[Self::Left, Self::Right, Self::Top, Self::Hidden]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Left => "Left Sidebar",
            Self::Right => "Right Sidebar",
            Self::Top => "Top Strip",
            Self::Hidden => "Hidden",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopBarPosition {
    Top,
    Bottom,
}

impl TopBarPosition {
    pub fn all() -> &'static [Self] {
        &[Self::Top, Self::Bottom]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusBarPosition {
    Bottom,
    Top,
    Hidden,
}

impl StatusBarPosition {
    pub fn all() -> &'static [Self] {
        &[Self::Bottom, Self::Top, Self::Hidden]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Bottom => "Bottom",
            Self::Top => "Top",
            Self::Hidden => "Hidden",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GatewaySection {
    KpiStrip,
    MenuColumns,
    QuickExport,
}

impl GatewaySection {
    pub fn label(&self) -> &'static str {
        match self {
            Self::KpiStrip => "KPI Summary Tiles",
            Self::MenuColumns => "Masters & Reports Columns",
            Self::QuickExport => "Quick PDF Export Bar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KpiTileKind {
    SalesTurnover,
    NetProfit,
    CashAndBank,
    NetGstPayable,
}

impl KpiTileKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SalesTurnover => "Sales Turnover",
            Self::NetProfit => "Net Profit",
            Self::CashAndBank => "Cash & Bank",
            Self::NetGstPayable => "Net GST Payable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextBoxAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl TextBoxAlign {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Center => "Center",
            Self::Right => "Right",
        }
    }

    #[allow(dead_code)]
    pub fn to_egui_align(&self) -> egui::Align {
        match self {
            Self::Left => egui::Align::Min,
            Self::Center => egui::Align::Center,
            Self::Right => egui::Align::Max,
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::Left, Self::Center, Self::Right]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiSizePreset {
    Compact,
    Standard,
    Comfortable,
    Large,
    ExtraLarge,
}

impl UiSizePreset {
    pub fn all() -> &'static [Self] {
        &[
            Self::Compact,
            Self::Standard,
            Self::Comfortable,
            Self::Large,
            Self::ExtraLarge,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Compact => "Compact (12px / 85%)",
            Self::Standard => "Standard (13.5px / 100%)",
            Self::Comfortable => "Comfortable (15px / 112%)",
            Self::Large => "Large (17px / 125%)",
            Self::ExtraLarge => "Extra Large (19px / 140%)",
        }
    }

    pub fn font_scale(&self) -> f32 {
        match self {
            Self::Compact => 0.89,
            Self::Standard => 1.0,
            Self::Comfortable => 1.11,
            Self::Large => 1.26,
            Self::ExtraLarge => 1.41,
        }
    }

    pub fn content_scale(&self) -> f32 {
        match self {
            Self::Compact => 0.85,
            Self::Standard => 1.0,
            Self::Comfortable => 1.12,
            Self::Large => 1.25,
            Self::ExtraLarge => 1.40,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub preset: ThemePreset,
    pub dark_mode: bool,
    pub panel_bg: [u8; 3],
    pub card_bg: [u8; 3],
    pub primary_color: [u8; 3],
    pub accent_color: [u8; 3],
    pub border_color: [u8; 3],
    pub corner_radius: f32,
    pub font_scale: f32,
    pub content_scale: f32,
    pub compact_mode: bool,
    pub font_family: crate::font_engine::FontFamilyChoice,
    pub custom_font_path: String,
    pub input_height: f32,
    pub input_width: f32,
    pub input_align: TextBoxAlign,
    pub button_height: f32,
    // Rearrangeable UI layout
    pub shortcut_bar_position: SidebarPosition,
    pub top_bar_position: TopBarPosition,
    pub status_bar_position: StatusBarPosition,
    pub gateway_sections: Vec<GatewaySection>,
    pub kpi_order: Vec<KpiTileKind>,
    pub hidden_kpis: Vec<KpiTileKind>,
    pub swap_menu_columns: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self::from_preset(ThemePreset::TCraftClassic)
    }
}

impl ThemeConfig {
    pub fn from_preset_with_mode(preset: ThemePreset, dark_mode: bool) -> Self {
        let mut cfg = Self::from_preset(preset);
        cfg.dark_mode = dark_mode;
        cfg
    }

    pub fn body_font_px(&self) -> f32 {
        (13.5 * self.font_scale.clamp(0.75, 1.60)).round()
    }

    pub fn set_body_font_px(&mut self, px: f32) {
        self.font_scale = (px / 13.5).clamp(0.75, 1.60);
    }

    pub fn apply_ui_size_preset(&mut self, size_preset: UiSizePreset) {
        self.font_scale = size_preset.font_scale();
        self.content_scale = size_preset.content_scale();
        self.compact_mode = matches!(size_preset, UiSizePreset::Compact);
    }

    pub fn from_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::TCraftClassic => Self {
                preset,
                dark_mode: false,
                panel_bg: [245, 247, 250],
                card_bg: [255, 255, 255],
                primary_color: [14, 92, 148],
                accent_color: [12, 74, 110],
                border_color: [222, 228, 236],
                corner_radius: 4.0,
                font_scale: 1.0,
                content_scale: 1.0,
                compact_mode: false,
                shortcut_bar_position: SidebarPosition::Right,
                top_bar_position: TopBarPosition::Top,
                status_bar_position: StatusBarPosition::Bottom,
                gateway_sections: vec![
                    GatewaySection::KpiStrip,
                    GatewaySection::MenuColumns,
                    GatewaySection::QuickExport,
                ],
                kpi_order: vec![
                    KpiTileKind::SalesTurnover,
                    KpiTileKind::NetProfit,
                    KpiTileKind::CashAndBank,
                    KpiTileKind::NetGstPayable,
                ],
                hidden_kpis: Vec::new(),
                swap_menu_columns: false,
                font_family: crate::font_engine::FontFamilyChoice::Inter,
                custom_font_path: String::new(),
                input_height: 26.0,
                input_width: 220.0,
                input_align: TextBoxAlign::Left,
                button_height: 26.0,
            },
            ThemePreset::FrappeBooks => Self {
                preset,
                dark_mode: false,
                panel_bg: [249, 250, 251],
                card_bg: [255, 255, 255],
                primary_color: [36, 144, 239], // Frappe Blue #2490EF
                accent_color: [31, 41, 55],
                border_color: [229, 231, 235],
                corner_radius: 8.0,
                font_scale: 1.02,
                content_scale: 1.0,
                compact_mode: false,
                shortcut_bar_position: SidebarPosition::Left,
                top_bar_position: TopBarPosition::Top,
                status_bar_position: StatusBarPosition::Bottom,
                gateway_sections: vec![
                    GatewaySection::KpiStrip,
                    GatewaySection::MenuColumns,
                    GatewaySection::QuickExport,
                ],
                kpi_order: vec![
                    KpiTileKind::SalesTurnover,
                    KpiTileKind::CashAndBank,
                    KpiTileKind::NetProfit,
                    KpiTileKind::NetGstPayable,
                ],
                hidden_kpis: Vec::new(),
                swap_menu_columns: false,
                font_family: crate::font_engine::FontFamilyChoice::Inter,
                custom_font_path: String::new(),
                input_height: 26.0,
                input_width: 220.0,
                input_align: TextBoxAlign::Left,
                button_height: 26.0,
            },
            ThemePreset::ZohoBooks => Self {
                preset,
                dark_mode: false,
                panel_bg: [244, 246, 249],
                card_bg: [255, 255, 255],
                primary_color: [44, 123, 229], // Zoho Blue #2C7BE5
                accent_color: [16, 185, 129],  // Zoho Emerald #10B981
                border_color: [220, 227, 236],
                corner_radius: 6.0,
                font_scale: 1.0,
                content_scale: 1.0,
                compact_mode: false,
                shortcut_bar_position: SidebarPosition::Left,
                top_bar_position: TopBarPosition::Top,
                status_bar_position: StatusBarPosition::Bottom,
                gateway_sections: vec![
                    GatewaySection::KpiStrip,
                    GatewaySection::MenuColumns,
                    GatewaySection::QuickExport,
                ],
                kpi_order: vec![
                    KpiTileKind::CashAndBank,
                    KpiTileKind::SalesTurnover,
                    KpiTileKind::NetProfit,
                    KpiTileKind::NetGstPayable,
                ],
                hidden_kpis: Vec::new(),
                swap_menu_columns: false,
                font_family: crate::font_engine::FontFamilyChoice::Inter,
                custom_font_path: String::new(),
                input_height: 26.0,
                input_width: 220.0,
                input_align: TextBoxAlign::Left,
                button_height: 26.0,
            },
            ThemePreset::QuickBooks => Self {
                preset,
                dark_mode: false,
                panel_bg: [244, 245, 248],
                card_bg: [255, 255, 255],
                primary_color: [44, 160, 28], // QuickBooks Green #2CA01C
                accent_color: [57, 58, 61],   // Intuit Charcoal #393A3D
                border_color: [212, 215, 220],
                corner_radius: 6.0,
                font_scale: 1.0,
                content_scale: 1.0,
                compact_mode: false,
                shortcut_bar_position: SidebarPosition::Left,
                top_bar_position: TopBarPosition::Top,
                status_bar_position: StatusBarPosition::Bottom,
                gateway_sections: vec![
                    GatewaySection::MenuColumns,
                    GatewaySection::KpiStrip,
                    GatewaySection::QuickExport,
                ],
                kpi_order: vec![
                    KpiTileKind::NetProfit,
                    KpiTileKind::SalesTurnover,
                    KpiTileKind::CashAndBank,
                    KpiTileKind::NetGstPayable,
                ],
                hidden_kpis: Vec::new(),
                swap_menu_columns: false,
                font_family: crate::font_engine::FontFamilyChoice::Inter,
                custom_font_path: String::new(),
                input_height: 26.0,
                input_width: 220.0,
                input_align: TextBoxAlign::Left,
                button_height: 26.0,
            },
            ThemePreset::TCraftO => Self {
                preset,
                dark_mode: false,
                panel_bg: [248, 249, 250],
                card_bg: [255, 255, 255],
                primary_color: [113, 75, 103], // Plum Purple #714B67
                accent_color: [1, 126, 132],   // Deep Teal #017E84
                border_color: [222, 226, 230],
                corner_radius: 4.0,
                font_scale: 1.0,
                content_scale: 1.0,
                compact_mode: false,
                shortcut_bar_position: SidebarPosition::Top,
                top_bar_position: TopBarPosition::Top,
                status_bar_position: StatusBarPosition::Bottom,
                gateway_sections: vec![
                    GatewaySection::MenuColumns,
                    GatewaySection::KpiStrip,
                    GatewaySection::QuickExport,
                ],
                kpi_order: vec![
                    KpiTileKind::SalesTurnover,
                    KpiTileKind::NetProfit,
                    KpiTileKind::NetGstPayable,
                    KpiTileKind::CashAndBank,
                ],
                hidden_kpis: Vec::new(),
                swap_menu_columns: true,
                font_family: crate::font_engine::FontFamilyChoice::Inter,
                custom_font_path: String::new(),
                input_height: 26.0,
                input_width: 220.0,
                input_align: TextBoxAlign::Left,
                button_height: 26.0,
            },
        }
    }

    pub fn panel_c32(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(24, 28, 36)
        } else {
            Color32::from_rgb(self.panel_bg[0], self.panel_bg[1], self.panel_bg[2])
        }
    }

    pub fn card_c32(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(33, 39, 50)
        } else {
            Color32::from_rgb(self.card_bg[0], self.card_bg[1], self.card_bg[2])
        }
    }

    pub fn primary_c32(&self) -> Color32 {
        Color32::from_rgb(self.primary_color[0], self.primary_color[1], self.primary_color[2])
    }

    pub fn accent_c32(&self) -> Color32 {
        Color32::from_rgb(self.accent_color[0], self.accent_color[1], self.accent_color[2])
    }

    pub fn border_c32(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(55, 65, 81)
        } else {
            Color32::from_rgb(self.border_color[0], self.border_color[1], self.border_color[2])
        }
    }

    pub fn muted_text_c32(&self) -> Color32 {
        if self.dark_mode {
            Color32::from_rgb(156, 163, 175)
        } else {
            Color32::from_rgb(100, 116, 139)
        }
    }
}

pub fn apply_theme_to_egui(ctx: &Context, cfg: &ThemeConfig) {
    let mut visuals = if cfg.dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    let panel_bg = cfg.panel_c32();
    let card_bg = cfg.card_c32();
    let primary = cfg.primary_c32();
    let border = cfg.border_c32();
    let rounding = Rounding::same(cfg.corner_radius.clamp(0.0, 16.0));

    visuals.panel_fill = panel_bg;
    visuals.window_fill = card_bg;
    visuals.extreme_bg_color = card_bg;
    visuals.selection.bg_fill = primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.noninteractive.bg_fill = card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.rounding = rounding;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
    visuals.widgets.inactive.bg_fill = if cfg.dark_mode {
        Color32::from_rgb(38, 43, 52)
    } else {
        Color32::from_rgb(248, 250, 252)
    };
    visuals.widgets.hovered.rounding = rounding;
    visuals.widgets.active.rounding = rounding;
    visuals.widgets.open.rounding = rounding;

    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, primary);
    visuals.text_cursor.stroke = Stroke::new(2.0_f32, primary);
    visuals.window_rounding = rounding;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    let fscale = cfg.font_scale.clamp(0.75, 1.60);
    let body_px = 13.5 * fscale;
    let min_ctrl_h = body_px + 10.0;
    let cscale = cfg.content_scale.clamp(0.75, 1.50);
    let input_h = (cfg.input_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0);
    let input_w = (cfg.input_width * cscale).clamp(120.0, 540.0);
    let btn_h = (cfg.button_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0);
    let btn_pad_y = ((btn_h - body_px) * 0.45).clamp(3.0, 14.0);
    style.spacing.interact_size = egui::vec2((40.0 * cscale).clamp(30.0, 64.0), input_h);
    style.spacing.text_edit_width = input_w;
    if cfg.compact_mode {
        style.spacing.item_spacing = egui::vec2(6.0 * cscale, 4.0 * cscale);
        style.spacing.button_padding = egui::vec2(8.0 * cscale, btn_pad_y.min(5.0));
        style.spacing.window_margin = egui::Margin::same(8.0 * cscale);
    } else {
        style.spacing.item_spacing = egui::vec2(8.0 * cscale, 6.0 * cscale);
        style.spacing.button_padding = egui::vec2(10.0 * cscale, btn_pad_y);
        style.spacing.window_margin = egui::Margin::same(10.0 * cscale);
    }
    let scale = fscale;
    for (text_style, font_id) in style.text_styles.iter_mut() {
        let base = match text_style {
            egui::TextStyle::Small => 10.5,
            egui::TextStyle::Body => 13.5,
            egui::TextStyle::Button => 13.0,
            egui::TextStyle::Heading => 19.0,
            egui::TextStyle::Monospace => 13.0,
            egui::TextStyle::Name(_) => 13.5,
        };
        font_id.size = base * scale;
    }
    ctx.set_style(style);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_five_presets_and_layout_rearrangement() {
        assert_eq!(ThemePreset::ZohoBooks.label(), "TCraft-Z");
        assert_eq!(ThemePreset::QuickBooks.label(), "TCraft-Q");
        assert_eq!(ThemePreset::TCraftO.label(), "TCraft-O");

        for preset in ThemePreset::all() {
            let cfg = ThemeConfig::from_preset(*preset);
            assert_eq!(cfg.preset, *preset);
            assert!(!cfg.dark_mode);
            assert_eq!(cfg.gateway_sections.len(), 3);
            assert_eq!(cfg.kpi_order.len(), 4);
            let dark_cfg = ThemeConfig::from_preset_with_mode(*preset, true);
            assert!(dark_cfg.dark_mode);
            assert_eq!(dark_cfg.panel_c32(), Color32::from_rgb(24, 28, 36));
            let json = serde_json::to_string(&dark_cfg).unwrap();
            let parsed: ThemeConfig = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.preset, *preset);
            assert!(parsed.dark_mode);
            assert_eq!(parsed.primary_color, cfg.primary_color);
        }

        // Verify distinct brand colors for FrappeBooks, ZohoBooks, QuickBooks, TCraftO
        let frappe = ThemeConfig::from_preset(ThemePreset::FrappeBooks);
        let zoho = ThemeConfig::from_preset(ThemePreset::ZohoBooks);
        let qb = ThemeConfig::from_preset(ThemePreset::QuickBooks);
        let tcraft_o = ThemeConfig::from_preset(ThemePreset::TCraftO);
        assert_ne!(frappe.primary_color, qb.primary_color);
        assert_ne!(zoho.primary_color, tcraft_o.primary_color);
        assert_eq!(tcraft_o.shortcut_bar_position, SidebarPosition::Top);
        assert!(tcraft_o.swap_menu_columns);
    }
}
