use egui::{
    Color32, CursorIcon, FontId, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo,
    WidgetType,
};

/// Compact button with a custom color. Hover, press and border shades are derived from it.
pub struct SlimButton {
    text: String,
    color: Color32,
}

impl SlimButton {
    pub fn new(text: impl Into<String>, color: Color32) -> Self {
        Self {
            text: text.into(),
            color,
        }
    }
}

impl Widget for SlimButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let padding = egui::vec2(10.0, 4.0);
        let text_color = ui.visuals().strong_text_color();
        let galley =
            ui.painter()
                .layout_no_wrap(self.text, FontId::proportional(13.0), text_color);

        let (rect, response) =
            ui.allocate_exact_size(galley.size() + padding * 2.0, Sense::click());
        response.widget_info(|| {
            WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), galley.text())
        });

        if ui.is_rect_visible(rect) {
            let fill = if response.is_pointer_button_down_on() {
                self.color.lerp_to_gamma(Color32::BLACK, 0.15)
            } else if response.hovered() {
                self.color.lerp_to_gamma(Color32::WHITE, 0.08)
            } else {
                self.color
            };

            let lift = if response.hovered() || response.has_focus() {
                0.30
            } else {
                0.15
            };
            let border = Stroke::new(1.0, self.color.lerp_to_gamma(Color32::WHITE, lift));

            ui.painter()
                .rect(rect, 6.0, fill, border, StrokeKind::Inside);
            ui.painter()
                .galley(rect.center() - galley.size() / 2.0, galley, text_color);
        }

        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
