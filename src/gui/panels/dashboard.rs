use egui_extras::{Size, StripBuilder};

use crate::gui::panels::{Screen, navigation};
use super::{navigation, browser, information};



pub struct Dashboard {

}

impl Dashboard {
    pub fn new() -> Self {
        return Self {

        };
    }
}

impl Screen for Dashboard {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        StripBuilder::new(ui)
            .size(Size::relative(0.12))
            .size(Size::relative(0.7))
            .size(Size::remainder())
            .horizontal(|mut strip| {
                strip.cell(|ui| navigation::show(ui));
                strip.cell(|ui| browser::show(ui));
                strip.cell(|ui| information::show(ui));
            });

        return Vec::new();
    }
}
