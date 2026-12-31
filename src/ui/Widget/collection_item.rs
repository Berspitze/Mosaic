use egui::{Color32, FontId, Ui, Vec2, Widget};

use crate::{ui::theme::Theme};

pub struct CollectionItem<'a> {
    theme: &'a Theme,
    name: String,
    path: String,
    icon: &'a egui::TextureHandle,
    color: Color32,
}

impl<'a> CollectionItem<'a> {
    pub fn new(
        theme: &'a Theme,
        name: impl Into<String>,
        path: impl Into<String>,
        icon: &'a egui::TextureHandle,
        color: Color32,
    ) -> Self {
        return Self {
            theme,
            name: name.into(),
            path: path.into(),
            icon,
            color,
        };
    }

}


impl<'a> Widget for CollectionItem<'a> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let height = 68.0;
        let width = ui.available_width();

        let response = ui.allocate_response(
            Vec2::new(width, height),
            egui::Sense::click(),
        );

        let rect = response.rect;
        let painter = ui.painter();

        // Hover background
        if response.hovered() {
            painter.rect_filled(
                rect,
                6.0,
                ui.visuals().widgets.hovered.bg_fill,
            );
        }

        // Icon background
        let icon_rect = egui::Rect::from_min_size(
            rect.min + Vec2::new(12.0, 13.0),
            Vec2::splat(42.0),
        );

        painter.rect_filled(
            icon_rect,
            9.0,
            self.color,
        );

        // Icon
        let icon_size = Vec2::splat(22.0);

        let icon_rect = egui::Rect::from_center_size(
            icon_rect.center(),
            icon_size,
        );

        painter.image(
            self.icon.id(),
            icon_rect,
            egui::Rect::from_min_max(
                egui::pos2(0.0, 0.0),
                egui::pos2(1.0, 1.0),
            ),
            Color32::WHITE,
        );

        // Name
        painter.text(
            rect.min + Vec2::new(66.0, 20.0),
            egui::Align2::LEFT_CENTER,
            &self.name,
            FontId::proportional(14.0),
            ui.visuals().text_color(),
        );

        // Path
        painter.text(
            rect.min + Vec2::new(66.0, 43.0),
            egui::Align2::LEFT_CENTER,
            &self.path,
            FontId::proportional(11.0),
            ui.visuals().weak_text_color(),
        );

        return response;
    } 
}
