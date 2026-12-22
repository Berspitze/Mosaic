use std::{collections::BTreeMap, path::Path, sync::Arc};

use egui::{Color32, Context, CornerRadius, FontDefinitions, FontFamily, FontId, Margin, Stroke, TextStyle, Visuals};

pub struct Theme {
    pub colors: Colors,
    pub typography: Typography,
    pub spacing: Spacing,
    pub geometry: Geometry,
}

#[derive(Clone)]
pub struct Colors {
    // background
    pub background: Color32,
    pub surface: Color32,
    pub surface_raised: Color32,
    pub input: Color32,

    // text
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // accent
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_active: Color32,

    // Borders and states
    pub border: Color32,
    pub border_subtle: Color32,
    pub selection: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub success: Color32,

}

#[derive(Clone)]
pub struct Typography {
    pub caption: f32,
    pub body: f32,
    pub button: f32,
    pub subtitle: f32,
    pub heading: f32,
    pub hero: f32,
}

#[derive(Clone)]
pub struct Spacing {
    pub extra_small: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub extra_large: f32,
    pub extra_extra_large: f32,

    pub item: egui::Vec2,
    pub button_padding: egui::Vec2,
    pub window_padding: f32,
}

#[derive(Clone)]
pub struct Geometry {
    pub small_radius: u8,
    pub medium_radius: u8,
    pub large_radius: u8,
    pub border_width: f32,
}

impl Default for Theme {
    fn default() -> Self {
        return Self {
            colors: Colors {
                background: Color32::from_rgb(26, 26, 26),
                surface: Color32::from_rgb(31, 31, 31),
                surface_raised: Color32::from_rgb(38, 38, 38),
                input: Color32::from_rgb(35, 35, 35),

                text: Color32::from_rgb(205, 205, 205),
                text_secondary: Color32::from_rgb(145, 145, 145),
                text_muted: Color32::from_rgb(100, 100, 100),

                accent: Color32::from_rgb(218, 99, 55),
                accent_hover: Color32::from_rgb(235, 117, 70),
                accent_active: Color32::from_rgb(185, 78, 42),

                border: Color32::from_rgb(65, 65, 65),
                border_subtle: Color32::from_rgb(48, 48, 48),
                selection: Color32::from_rgb(95, 55, 40),

                error: Color32::from_rgb(220, 85, 85),
                warning: Color32::from_rgb(225, 165, 75),
                success: Color32::from_rgb(100, 175, 125),
            },

            typography: Typography {
                caption: 8.0,
                body: 13.0,
                button: 12.0,
                subtitle: 14.0,
                heading: 20.0,
                hero: 26.0,
            },

            spacing: Spacing {
                extra_small: 4.0,
                small: 8.0,
                medium: 12.0,
                large: 16.0,
                extra_large: 24.0,
                extra_extra_large: 32.0,

                item: egui::Vec2::new(8.0, 8.0),
                button_padding: egui::Vec2::new(12.0, 7.0),
                window_padding: 16.0,
            },

            geometry: Geometry {
                small_radius: 3,
                medium_radius: 5,
                large_radius: 8,
                border_width: 1.0,
            },
        };
    }
}

impl Theme {
    pub fn apply(&self, ctx: &Context) {
        let c = &self.colors;

        let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();

        // Typography
        style.text_styles = BTreeMap::from([
            (
                TextStyle::Small,
                FontId::proportional(self.typography.caption),
            ),
            (
                TextStyle::Body,
                FontId::proportional(self.typography.body),
            ),
            (
                TextStyle::Button,
                FontId::proportional(self.typography.button),
            ),
            (
                TextStyle::Heading,
                FontId::proportional(self.typography.heading),
            ),
            (
                TextStyle::Monospace,
                FontId::monospace(self.typography.body),
            ),
            (
                TextStyle::Name("Subtitle".into()),
                FontId::proportional(self.typography.subtitle),
            ),
            (
                TextStyle::Name("Display".into()),
                FontId::proportional(self.typography.hero),
            ),
        ]);

        // Spacing
        style.spacing.item_spacing = self.spacing.item;
        style.spacing.button_padding = self.spacing.button_padding;
        style.spacing.window_margin =
            Margin::same(self.spacing.window_padding as i8);

        // Visuals
        let mut visuals = egui::Visuals::dark();

        visuals.dark_mode = true;
        visuals.override_text_color = Some(c.text);
        visuals.weak_text_color = Some(c.text_secondary);
        visuals.code_bg_color = c.text_muted;


        visuals.panel_fill = c.background;
        visuals.window_fill = c.surface;
        visuals.extreme_bg_color = c.input;
        visuals.faint_bg_color = c.surface_raised;
        visuals.hyperlink_color = c.accent;

        visuals.window_corner_radius =
            egui::CornerRadius::same(self.geometry.medium_radius);

        visuals.window_stroke =
            Stroke::new(self.geometry.border_width, c.border);

        visuals.selection.bg_fill = c.selection;
        visuals.selection.stroke = Stroke::new(1.0, c.accent);

        style.visuals = visuals;

        ctx.set_style_of(egui::Theme::Dark, style);
    }

    /// load font dynamically from mem
    pub fn setup_fonts(
        &self, // TODO: add later font registry for supported fonts in theme
        ctx: &egui::Context,
        regular: &Path,
        bold: &Path,
    ) -> std::io::Result<()> {
        let regular = std::fs::read(regular)?;
        let bold = std::fs::read(bold)?;

        let mut fonts = FontDefinitions::default();

        fonts
            .font_data
            .insert("ui_regular".into(), Arc::new(egui::FontData::from_owned(regular)));
        fonts
            .font_data
            .insert("ui_bold".into(), Arc::new(egui::FontData::from_owned(bold)));

        // Chosen font first; the existing fonts stay as fallbacks (symbols, emoji).
        let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
        proportional.insert(0, "ui_regular".into());

        let mut semibold = proportional.clone();
        semibold[0] = "ui_bold".into();
        fonts
            .families
            .insert(FontFamily::Name("semibold".into()), semibold);

        ctx.set_fonts(fonts);
        return Ok(());
    }
}
