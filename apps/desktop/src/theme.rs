//! Visual themes and scientific color styling for MatRust Studio.

use egui::{Color32, Stroke, Visuals};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: ThemeMode,
    pub background: Color32,
    pub panel_bg: Color32,
    pub editor_bg: Color32,
    pub gutter_bg: Color32,
    pub gutter_fg: Color32,
    pub border: Color32,
    pub active_tab: Color32,
    pub inactive_tab: Color32,
    pub accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,

    // Selection & Tab Tokens (WCAG compliant >= 4.5:1)
    pub selected_bg: Color32,
    pub selected_fg: Color32,
    pub selected_hover_bg: Color32,
    pub chip_selected_bg: Color32,
    pub chip_selected_fg: Color32,
    pub chip_idle_bg: Color32,
    pub chip_idle_fg: Color32,
    pub tab_active_bg: Color32,
    pub tab_active_fg: Color32,
    pub tab_inactive_bg: Color32,
    pub tab_inactive_fg: Color32,

    // Syntax Highlighting
    pub syn_keyword: Color32,
    pub syn_builtin: Color32,
    pub syn_string: Color32,
    pub syn_comment: Color32,
    pub syn_number: Color32,
    pub syn_operator: Color32,
}

impl Theme {
    pub fn dark() -> Self {
        let panel_bg = Color32::from_rgb(0x20, 0x20, 0x20);
        let accent = Color32::from_rgb(0x00, 0x7A, 0xCC); // MATLAB / VS Code Blue
        let text_primary = Color32::from_rgb(0xEE, 0xEE, 0xEE);
        let text_secondary = Color32::from_rgb(0xAA, 0xAA, 0xAA);

        let selected_bg = Color32::from_rgb(0x00, 0x4D, 0x80);
        let selected_fg = pick_contrasting_text(selected_bg);
        let selected_hover_bg = Color32::from_rgb(0x00, 0x5E, 0x99);
        let chip_selected_bg = accent;
        let chip_selected_fg = pick_contrasting_text(chip_selected_bg);
        let chip_idle_bg = panel_bg;
        let chip_idle_fg = text_secondary;
        let tab_active_bg = selected_bg;
        let tab_active_fg = pick_contrasting_text(tab_active_bg);
        let tab_inactive_bg = panel_bg;
        let tab_inactive_fg = text_primary;

        Self {
            mode: ThemeMode::Dark,
            background: Color32::from_rgb(0x18, 0x18, 0x18),
            panel_bg,
            editor_bg: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            gutter_bg: Color32::from_rgb(0x25, 0x25, 0x26),
            gutter_fg: Color32::from_rgb(0x85, 0x85, 0x85),
            border: Color32::from_rgb(0x70, 0x70, 0x70),
            active_tab: Color32::from_rgb(0x2D, 0x2D, 0x2D),
            inactive_tab: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            accent,
            text_primary,
            text_secondary,
            success: Color32::from_rgb(0x4E, 0xC9, 0xB0),
            warning: Color32::from_rgb(0xCE, 0x91, 0x78),
            error: Color32::from_rgb(0xF4, 0x47, 0x47),

            selected_bg,
            selected_fg,
            selected_hover_bg,
            chip_selected_bg,
            chip_selected_fg,
            chip_idle_bg,
            chip_idle_fg,
            tab_active_bg,
            tab_active_fg,
            tab_inactive_bg,
            tab_inactive_fg,

            // Syntax colors
            syn_keyword: Color32::from_rgb(0x56, 0x9C, 0xD6), // Keyword blue
            syn_builtin: Color32::from_rgb(0x4E, 0xC9, 0xB0), // Builtin teal
            syn_string: Color32::from_rgb(0xCE, 0x91, 0x78),  // String salmon
            syn_comment: Color32::from_rgb(0x6A, 0x99, 0x55), // Comment green
            syn_number: Color32::from_rgb(0xB5, 0xCE, 0xA8),  // Number light green
            syn_operator: Color32::from_rgb(0xD4, 0xD4, 0xD4), // Operator neutral
        }
    }

    pub fn light() -> Self {
        let panel_bg = Color32::from_rgb(0xF8, 0xF8, 0xF8);
        let accent = Color32::from_rgb(0x00, 0x5F, 0xB8);
        let text_primary = Color32::from_rgb(0x18, 0x18, 0x18);
        let text_secondary = Color32::from_rgb(0x59, 0x59, 0x59);

        let selected_bg = Color32::from_rgb(0xBA, 0xDC, 0xF9);
        let selected_fg = pick_contrasting_text(selected_bg);
        let selected_hover_bg = Color32::from_rgb(0xA6, 0xCF, 0xF5);
        let chip_selected_bg = accent;
        let chip_selected_fg = pick_contrasting_text(chip_selected_bg);
        let chip_idle_bg = panel_bg;
        let chip_idle_fg = text_secondary;
        let tab_active_bg = selected_bg;
        let tab_active_fg = pick_contrasting_text(tab_active_bg);
        let tab_inactive_bg = panel_bg;
        let tab_inactive_fg = text_primary;

        Self {
            mode: ThemeMode::Light,
            background: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            panel_bg,
            editor_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            gutter_bg: Color32::from_rgb(0xEB, 0xEB, 0xEB),
            gutter_fg: Color32::from_rgb(0x6E, 0x6E, 0x6E),
            border: Color32::from_rgb(0x84, 0x84, 0x84),
            active_tab: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            inactive_tab: Color32::from_rgb(0xEC, 0xEC, 0xEC),
            accent,
            text_primary,
            text_secondary,
            success: Color32::from_rgb(0x10, 0x7C, 0x10),
            warning: Color32::from_rgb(0x79, 0x5E, 0x26),
            error: Color32::from_rgb(0xA8, 0x00, 0x00),

            selected_bg,
            selected_fg,
            selected_hover_bg,
            chip_selected_bg,
            chip_selected_fg,
            chip_idle_bg,
            chip_idle_fg,
            tab_active_bg,
            tab_active_fg,
            tab_inactive_bg,
            tab_inactive_fg,

            // Syntax colors
            syn_keyword: Color32::from_rgb(0x00, 0x00, 0xFF),
            syn_builtin: Color32::from_rgb(0x26, 0x7F, 0x99),
            syn_string: Color32::from_rgb(0xA3, 0x15, 0x15),
            syn_comment: Color32::from_rgb(0x00, 0x80, 0x00),
            syn_number: Color32::from_rgb(0x09, 0x86, 0x58),
            syn_operator: Color32::from_rgb(0x00, 0x00, 0x00),
        }
    }

    pub fn apply_to_visuals(&self, visuals: &mut Visuals) {
        match self.mode {
            ThemeMode::Dark => {
                visuals.dark_mode = true;
                visuals.panel_fill = self.panel_bg;
                visuals.window_fill = self.background;
                visuals.faint_bg_color = Color32::from_rgb(0x1A, 0x1A, 0x1A);
                visuals.extreme_bg_color = Color32::from_rgb(0x12, 0x12, 0x12);
                visuals.code_bg_color = self.editor_bg;
                visuals.hyperlink_color = Color32::from_rgb(0x40, 0xA9, 0xFF);
                visuals.warn_fg_color = self.warning;
                visuals.error_fg_color = self.error;

                visuals.selection.bg_fill = self.selected_bg;
                visuals.selection.stroke = Stroke::new(1.0_f32, self.selected_fg);

                let border_hover = Color32::from_rgb(0x90, 0x90, 0x90);
                let border_active = Color32::from_rgb(0x00, 0x98, 0xFF);

                visuals.widgets.noninteractive = egui::style::WidgetVisuals {
                    bg_fill: self.panel_bg,
                    weak_bg_fill: self.panel_bg,
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, self.text_primary),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
                visuals.widgets.inactive = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0x28, 0x28, 0x28),
                    weak_bg_fill: Color32::from_rgb(0x28, 0x28, 0x28),
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, self.text_primary),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
                visuals.widgets.hovered = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0x38, 0x38, 0x38),
                    weak_bg_fill: Color32::from_rgb(0x38, 0x38, 0x38),
                    bg_stroke: Stroke::new(1.0_f32, border_hover),
                    fg_stroke: Stroke::new(1.0_f32, Color32::WHITE),
                    corner_radius: egui::CornerRadius::same(3),
                    expansion: 1.0,
                };
                visuals.widgets.active = egui::style::WidgetVisuals {
                    bg_fill: self.selected_bg,
                    weak_bg_fill: self.selected_bg,
                    bg_stroke: Stroke::new(1.0_f32, border_active),
                    fg_stroke: Stroke::new(1.0_f32, self.selected_fg),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 1.0,
                };
                visuals.widgets.open = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0x30, 0x30, 0x30),
                    weak_bg_fill: Color32::from_rgb(0x30, 0x30, 0x30),
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, Color32::WHITE),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
            }
            ThemeMode::Light => {
                visuals.dark_mode = false;
                visuals.panel_fill = self.panel_bg;
                visuals.window_fill = self.background;
                visuals.faint_bg_color = Color32::from_rgb(0xF4, 0xF4, 0xF4);
                visuals.extreme_bg_color = Color32::from_rgb(0xEA, 0xEA, 0xEA);
                visuals.code_bg_color = self.editor_bg;
                visuals.hyperlink_color = Color32::from_rgb(0x00, 0x5A, 0x9E);
                visuals.warn_fg_color = self.warning;
                visuals.error_fg_color = self.error;

                visuals.selection.bg_fill = self.selected_bg;
                visuals.selection.stroke = Stroke::new(1.0_f32, self.selected_fg);

                let border_hover = Color32::from_rgb(0x50, 0x50, 0x50);
                let border_active = Color32::from_rgb(0x00, 0x5F, 0xB8);

                visuals.widgets.noninteractive = egui::style::WidgetVisuals {
                    bg_fill: self.panel_bg,
                    weak_bg_fill: self.panel_bg,
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, self.text_primary),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
                visuals.widgets.inactive = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0xFA, 0xFA, 0xFA),
                    weak_bg_fill: Color32::from_rgb(0xEE, 0xEE, 0xEE),
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, self.text_primary),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
                visuals.widgets.hovered = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0xE5, 0xE5, 0xE5),
                    weak_bg_fill: Color32::from_rgb(0xE0, 0xE0, 0xE0),
                    bg_stroke: Stroke::new(1.0_f32, border_hover),
                    fg_stroke: Stroke::new(1.0_f32, Color32::BLACK),
                    corner_radius: egui::CornerRadius::same(3),
                    expansion: 1.0,
                };
                visuals.widgets.active = egui::style::WidgetVisuals {
                    bg_fill: self.selected_bg,
                    weak_bg_fill: self.selected_bg,
                    bg_stroke: Stroke::new(1.0_f32, border_active),
                    fg_stroke: Stroke::new(1.0_f32, self.selected_fg),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 1.0,
                };
                visuals.widgets.open = egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(0xE8, 0xE8, 0xE8),
                    weak_bg_fill: Color32::from_rgb(0xE8, 0xE8, 0xE8),
                    bg_stroke: Stroke::new(1.0_f32, self.border),
                    fg_stroke: Stroke::new(1.0_f32, Color32::BLACK),
                    corner_radius: egui::CornerRadius::same(2),
                    expansion: 0.0,
                };
            }
        }
    }

    /// Returns `(bg_color, text_color)` for an accent button, picking black or white text
    /// by WCAG contrast ratio against the accent background (guaranteeing >= 4.5:1).
    pub fn accent_button(&self) -> (Color32, Color32) {
        (self.accent, pick_contrasting_text(self.accent))
    }
}

/// Returns black or white text color depending on which gives higher WCAG contrast against `bg`.
pub fn pick_contrasting_text(bg: Color32) -> Color32 {
    let white_ratio = contrast_ratio(Color32::WHITE, bg);
    let black_ratio = contrast_ratio(Color32::BLACK, bg);
    if white_ratio >= black_ratio {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

/// Computes the relative luminance of an sRGB Color32 according to WCAG 2.1.
pub fn relative_luminance(c: Color32) -> f64 {
    fn to_linear(c_u8: u8) -> f64 {
        let s = c_u8 as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * to_linear(c.r()) + 0.7152 * to_linear(c.g()) + 0.0722 * to_linear(c.b())
}

/// Computes the WCAG 2.1 contrast ratio between two colors (range: 1.0 to 21.0).
pub fn contrast_ratio(c1: Color32, c2: Color32) -> f64 {
    let l1 = relative_luminance(c1);
    let l2 = relative_luminance(c2);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Blends a foreground color over a background color when alpha < 255.
pub fn composite_over(fg: Color32, bg: Color32) -> Color32 {
    let a = fg.a() as f64 / 255.0;
    if a >= 1.0 {
        return fg;
    }
    let r = (fg.r() as f64 * a + bg.r() as f64 * (1.0 - a)).round() as u8;
    let g = (fg.g() as f64 * a + bg.g() as f64 * (1.0 - a)).round() as u8;
    let b = (fg.b() as f64 * a + bg.b() as f64 * (1.0 - a)).round() as u8;
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Visuals;

    #[test]
    fn test_wcag_contrast_ratios_across_themes_and_states() {
        let themes = [
            ("Dark", Theme::dark(), Visuals::dark()),
            ("Light", Theme::light(), Visuals::light()),
        ];

        let mut failures = Vec::new();

        for (name, theme, mut visuals) in themes {
            theme.apply_to_visuals(&mut visuals);

            let states = [
                ("noninteractive", &visuals.widgets.noninteractive),
                ("inactive", &visuals.widgets.inactive),
                ("hovered", &visuals.widgets.hovered),
                ("active", &visuals.widgets.active),
                ("open", &visuals.widgets.open),
            ];

            for (state_name, widget) in states {
                // 1. Button text (weak_bg_fill composited over panel_fill)
                let button_bg = composite_over(widget.weak_bg_fill, visuals.panel_fill);
                let text_button_ratio = contrast_ratio(widget.fg_stroke.color, button_bg);
                if text_button_ratio < 4.5 {
                    failures.push(format!(
                        "[{name} - {state_name}] Button text contrast failed: {text_button_ratio:.2}:1 < 4.5:1 (fg={:?}, bg={:?})",
                        widget.fg_stroke.color, button_bg
                    ));
                }

                // 2. Widget text (bg_fill composited over panel_fill)
                let widget_bg = composite_over(widget.bg_fill, visuals.panel_fill);
                let text_widget_ratio = contrast_ratio(widget.fg_stroke.color, widget_bg);
                if text_widget_ratio < 4.5 {
                    failures.push(format!(
                        "[{name} - {state_name}] Widget text contrast failed: {text_widget_ratio:.2}:1 < 4.5:1 (fg={:?}, bg={:?})",
                        widget.fg_stroke.color, widget_bg
                    ));
                }

                // 3. Border contrast (bg_stroke against panel_fill)
                if widget.bg_stroke.width > 0.0 {
                    let border_ratio = contrast_ratio(widget.bg_stroke.color, visuals.panel_fill);
                    if border_ratio < 3.0 {
                        failures.push(format!(
                            "[{name} - {state_name}] Border contrast failed: {border_ratio:.2}:1 < 3.0:1 (border={:?}, panel_fill={:?})",
                            widget.bg_stroke.color, visuals.panel_fill
                        ));
                    }
                }
            }

            // 4. Selection contrast
            let sel_ratio =
                contrast_ratio(visuals.selection.stroke.color, visuals.selection.bg_fill);
            if sel_ratio < 4.5 {
                failures.push(format!(
                    "[{name}] Selection contrast failed: {sel_ratio:.2}:1 < 4.5:1 (fg={:?}, bg={:?})",
                    visuals.selection.stroke.color, visuals.selection.bg_fill
                ));
            }

            // 5. Hyperlink contrast
            let link_ratio = contrast_ratio(visuals.hyperlink_color, visuals.panel_fill);
            if link_ratio < 4.5 {
                failures.push(format!(
                    "[{name}] Hyperlink contrast failed: {link_ratio:.2}:1 < 4.5:1 (link={:?}, panel_fill={:?})",
                    visuals.hyperlink_color, visuals.panel_fill
                ));
            }

            // 6. Token pairs contrast (normal and hover states)
            let token_pairs = [
                (
                    "selected_fg on selected_bg",
                    theme.selected_fg,
                    theme.selected_bg,
                ),
                (
                    "selected_fg on selected_hover_bg",
                    theme.selected_fg,
                    theme.selected_hover_bg,
                ),
                (
                    "chip_selected_fg on chip_selected_bg",
                    theme.chip_selected_fg,
                    theme.chip_selected_bg,
                ),
                (
                    "chip_idle_fg on chip_idle_bg",
                    theme.chip_idle_fg,
                    theme.chip_idle_bg,
                ),
                (
                    "tab_active_fg on tab_active_bg",
                    theme.tab_active_fg,
                    theme.tab_active_bg,
                ),
                (
                    "tab_inactive_fg on tab_inactive_bg",
                    theme.tab_inactive_fg,
                    theme.tab_inactive_bg,
                ),
                (
                    "tab_inactive_fg on hovered bg",
                    theme.tab_inactive_fg,
                    visuals.widgets.hovered.bg_fill,
                ),
            ];

            for (pair_name, fg, bg) in token_pairs {
                let ratio = contrast_ratio(fg, bg);
                if ratio < 4.5 {
                    failures.push(format!(
                        "[{name} - {pair_name}] Token contrast failed: {ratio:.2}:1 < 4.5:1 (fg={:?}, bg={:?})",
                        fg, bg
                    ));
                }
            }
        }

        if !failures.is_empty() {
            eprintln!(
                "\n=== WCAG CONTRAST FAILURES ({} failures) ===",
                failures.len()
            );
            for f in &failures {
                eprintln!("  FAIL: {f}");
            }
            panic!(
                "WCAG contrast assertions failed ({} issues found)",
                failures.len()
            );
        }
    }
}
