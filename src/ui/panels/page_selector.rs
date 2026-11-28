use std::sync::Arc;

use crate::ui::{panels::Screen, theme::Theme};

pub struct PageSelector {
    pub page: usize,
    pub total_pages: usize,
    pub entry_per_page: usize,
    pub page_size: usize,

    pub theme: Arc<Theme>,
}

impl PageSelector {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            page: 0,
            total_pages: 0,
            entry_per_page: 0,
            page_size: 25,
            theme,
        };
    }
}

impl Screen for PageSelector {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "Showing {}–{} of {} results",
                    0,
                    25,
                    1245,
                )).color(ui.visuals().weak_text_color())
            );
        });

        return Vec::new();
    }
}
