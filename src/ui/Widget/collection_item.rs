use egui::{Color32, FontId, Ui, Vec2, Widget};

use crate::ui::{panels::search::MediaSort::NAME, theme::Theme};

pub struct CollectionItem<'a> {
    theme: &'a Theme,
    name: String,
    path: String,
    size: Vec2,
}

impl<'a> CollectionItem<'a> {
    pub fn new(
        theme: &'a Theme,
        name: impl Into<String>,
        path: impl Into<String>,
        size: Vec2,
    ) -> Self {
        return Self {
            theme,
            name: name.into(),
            path: path.into(),
            size,
        };
    }

}


impl<'a> Widget for CollectionItem<'a> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let response = ui.allocate_response(
            self.size,
            egui::Sense::click(),
        );

        let rect = response.rect;
        let painter = ui.painter();

        // Hover background
        if response.hovered() {
            painter.rect_filled(
                rect,
                6.0,
                self.theme.colors.selection,
            );
        }

        const NAME_SIZE: f32 = 14.0;
        const PATH_SIZE: f32 = 11.0;
        let margin: f32 = (self.size.y - NAME_SIZE - PATH_SIZE) / 2.5;

        // Name
        painter.text(
            rect.min + Vec2::new(margin, margin + NAME_SIZE / 2.0),
            egui::Align2::LEFT_CENTER,
            &self.name,
            FontId::proportional(NAME_SIZE),
            ui.visuals().text_color(),
        );

        // Path
        painter.text(
            rect.min + Vec2::new(margin, self.size.y - margin - PATH_SIZE / 2.0),
            egui::Align2::LEFT_CENTER,
            &self.path,
            FontId::proportional(PATH_SIZE),
            ui.visuals().weak_text_color(),
        );

        return response;
    } 
}
