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

