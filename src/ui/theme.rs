use egui::{Color32, Context, CornerRadius, Stroke, Visuals};

pub struct Theme {
    // Backgrounds
    pub background: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub sidebar: Color32,
    pub information: Color32,

    // Borders
    pub border: Color32,
    pub border_subtle: Color32,

    // Text
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // Accent
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,

    // Semantic
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            background: Color32::from_rgb(25, 27, 35),
            surface: Color32::from_rgb(34, 36, 46),
            surface_hover: Color32::from_rgb(45, 47, 59),
            surface_active: Color32::from_rgb(55, 55, 83),
            sidebar: Color32::from_rgb(29, 31, 40),
            information: Color32::from_rgb(31, 33, 43),

            border: Color32::from_rgb(57, 59, 72),
            border_subtle: Color32::from_rgb(46, 48, 59),

            text: Color32::from_rgb(237, 237, 245),
            text_secondary: Color32::from_rgb(179, 181, 197),
            text_muted: Color32::from_rgb(135, 137, 155),

            accent: Color32::from_rgb(112, 105, 255),
            accent_hover: Color32::from_rgb(132, 125, 255),
            accent_soft: Color32::from_rgb(63, 61, 119),

            success: Color32::from_rgb(100, 190, 110),
            warning: Color32::from_rgb(240, 170, 80),
            danger: Color32::from_rgb(235, 100, 110),
        }
    }

    pub fn apply(&self, ctx: &Context) {
        let mut visuals = Visuals::dark();

        visuals.panel_fill = self.background;
        visuals.window_fill = self.information;
        visuals.extreme_bg_color = self.background;
        visuals.faint_bg_color = self.surface;
        visuals.code_bg_color = self.surface;

        visuals.override_text_color = Some(self.text);

        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);

        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.fg_stroke =
            Stroke::new(1.0, self.text_secondary);

        visuals.widgets.inactive.bg_fill = self.surface;
        visuals.widgets.inactive.weak_bg_fill = self.surface;
        visuals.widgets.inactive.fg_stroke =
            Stroke::new(1.0, self.text_secondary);
        visuals.widgets.inactive.bg_stroke =
            Stroke::new(1.0, self.border);

        visuals.widgets.hovered.bg_fill = self.surface_hover;
        visuals.widgets.hovered.fg_stroke =
            Stroke::new(1.0, self.text);
        visuals.widgets.hovered.bg_stroke =
            Stroke::new(1.0, self.accent);

        visuals.widgets.active.bg_fill = self.surface_active;
        visuals.widgets.active.fg_stroke =
            Stroke::new(1.0, self.text);
        visuals.widgets.active.bg_stroke =
            Stroke::new(1.0, self.accent);

        visuals.widgets.open.bg_fill = self.surface_active;

        visuals.window_corner_radius = CornerRadius::same(12);
        visuals.menu_corner_radius = CornerRadius::same(8);
        visuals.window_stroke = Stroke::new(1.0, self.border);
        visuals.popup_shadow = egui::epaint::Shadow::NONE;

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();

        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(16);

        ctx.set_style_of(egui::Theme::Dark, style);
    }
}


/*


use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily,
    FontId, Margin, Stroke, TextStyle, Vec2,
};
use std::collections::BTreeMap;

// --------------------------------------------------
// Theme
// --------------------------------------------------

#[derive(Clone, Debug)]
pub struct Theme {
    pub colors: Colors,
    pub typography: Typography,
    pub spacing: Spacing,
    pub shapes: Shapes,
}

#[derive(Clone, Debug)]
pub struct Colors {
    // Backgrounds
    pub background: Color32,
    pub surface: Color32,
    pub surface_raised: Color32,
    pub input: Color32,

    // Text
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // Accent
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

#[derive(Clone, Debug)]
pub struct Typography {
    pub small: f32,
    pub body: f32,
    pub button: f32,
    pub subtitle: f32,
    pub heading: f32,
    pub display: f32,
}

#[derive(Clone, Debug)]
pub struct Spacing {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,

    pub item: Vec2,
    pub button_padding: Vec2,
    pub window_padding: f32,
}

#[derive(Clone, Debug)]
pub struct Shapes {
    pub small_radius: u8,
    pub medium_radius: u8,
    pub large_radius: u8,
    pub border_width: f32,
}

// --------------------------------------------------
// Default theme
// --------------------------------------------------

impl Default for Theme {
    fn default() -> Self {
        Self {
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
                small: 11.0,
                body: 15.0,
                button: 14.0,
                subtitle: 18.0,
                heading: 26.0,
                display: 36.0,
            },

            spacing: Spacing {
                xs: 4.0,
                sm: 8.0,
                md: 12.0,
                lg: 16.0,
                xl: 24.0,
                xxl: 32.0,

                item: Vec2::new(8.0, 8.0),
                button_padding: Vec2::new(12.0, 7.0),
                window_padding: 16.0,
            },

            shapes: Shapes {
                small_radius: 3,
                medium_radius: 5,
                large_radius: 8,
                border_width: 1.0,
            },
        }
    }
}

// --------------------------------------------------
// Apply theme to egui
// --------------------------------------------------

impl Theme {
    pub fn apply(&self, ctx: &Context) {
        let c = &self.colors;

        let mut style = (*ctx.style()).clone();

        // Typography
        style.text_styles = BTreeMap::from([
            (
                TextStyle::Small,
                FontId::proportional(self.typography.small),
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
                FontId::proportional(self.typography.display),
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

        visuals.panel_fill = c.background;
        visuals.window_fill = c.surface;
        visuals.extreme_bg_color = c.input;
        visuals.faint_bg_color = c.surface_raised;
        visuals.hyperlink_color = c.accent;

        visuals.window_corner_radius =
            egui::CornerRadius::same(self.shapes.medium_radius);

        visuals.window_stroke =
            Stroke::new(self.shapes.border_width, c.border);

        visuals.selection.bg_fill = c.selection;
        visuals.selection.stroke = Stroke::new(1.0, c.accent);

        style.visuals = visuals;

        ctx.set_style(style);
    }
}
*/
