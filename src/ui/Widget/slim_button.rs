use std::sync::Arc;

use egui::{Color32, CursorIcon, FontId, Role, Sense, Stroke, StrokeKind, Widget, WidgetInfo, response, vec2};

use crate::ui::theme::Theme;



pub struct SlimButton {
    text: String,
    theme: Arc<Theme>,
}

impl SlimButton {
    pub fn new(text: impl Into<String>, theme: Arc<Theme>) -> Self {
        return Self {
            text: text.into(),
            theme,
        };
    }
}

impl Widget for SlimButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        // let padding = egui::vec2();
        let padding = vec2(7.0, 3.5);
        let text_color = self.theme.colors.text;
        let button = ui.painter().layout_no_wrap(
            self.text,
            FontId::proportional(13.0),
            text_color
        );

        let (rect, response) = ui.allocate_exact_size(
            button.size() + padding * 2.0,
            Sense::click(),
        );

        // accessibility because why not
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Button, ui.is_enabled(), button.text())
        });

        if ui.is_rect_visible(rect) {
            let bg = self.theme.colors.selection;
            let fill = if response.is_pointer_button_down_on() {
                bg.lerp_to_gamma(Color32::BLACK, 0.15)
            } else if response.hovered() {
                bg.lerp_to_gamma(Color32::WHITE, 0.08)
            } else {
                bg
            };

            let lift = if response.hovered() || response.has_focus() {
                0.30
            } else {
                0.15
            };
            let border = Stroke::new(1.0, bg.lerp_to_gamma(Color32::WHITE, lift));

            // button
            ui.painter().rect(
                rect, 
                6.0, 
                fill, 
                border, 
                StrokeKind::Inside
            );

            // text
            ui.painter().galley(
                rect.center() - button.size() / 2.0, 
                button, 
                text_color
            );
        }

        return response.on_hover_cursor(CursorIcon::PointingHand);
    }
}
