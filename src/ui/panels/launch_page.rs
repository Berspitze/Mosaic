use std::{path::{Path, PathBuf}, sync::Arc};

use egui::{CornerRadius, Frame, Margin, RichText, TextEdit};
use egui_extras::{Size, StripBuilder};

use crate::{database::collection::Collection, gui::{panels::Screen, theme::Theme}};

/// For selecting database to utilize for Mosaic
/// Saves paths to recently used ones, otherwise open
pub struct LaunchPagePanel {
    collections: Vec<Collection>,
    query: String,
    preview: Option<usize>, // preview indexes into projects
    status: String,

    theme: Arc<Theme>,
}

impl LaunchPagePanel {
    pub fn new(theme: Arc<Theme>) -> Self {
        let path1 = Path::new("/Volumes/ExternalDrive");
        let path2 = Path::new("/Users/bearn/Documents/TestGallery/");

        return Self {
            collections: vec![
                Collection::new(path1, String::new()),
                Collection::new(path2, String::new()),
            ],
            query: String::new(),
            preview: None,
            status: String::new(),
            theme,
        };
    }

    // ----- UI -----
    // pub fn status_bar_ui(&mut self, ui: &mut egui::Ui) {
    //     Frame::new()
    //         .fill(self.theme.panel)
    //         .inner_margin(Margin::symmetric(16, 8))
    //         .show(ui, |ui| {
    //             ui.set_width(ui.available_width());
    //             ui.horizontal(|ui| {
    //                 let msg = if self.status.is_empty() {
    //                     "↑ ↓ navigate   ·   Enter open   ·   Esc clear search"
    //                 } else {
    //                     &self.status
    //                 };
    //
    //                 ui.label(RichText::new(msg).size(12.0).color(self.theme.text));
    //             });
    //         });
    // }

//     pub fn info_ui(&mut self, ui: &mut egui::Ui) {
//         ui.vertical(:)
//     }
//
//     pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
//         let text = self.theme.text;
//         let dim = text.gamma_multiply(0.6);
//
//
//         ui.add_space(8.0);
//         ui.label(RichText::new("Collections").size(26.0).strong().color(text));
//         Frame::new()
//             .fill(self.theme.panel)
//             .corner_radius(self.theme.corner_radius())
//             .inner_margin(Margin::symmetric(12, 8))
//             .show(ui, |ui| {
//                 ui.set_width(ui.available_width());
//                 ui.horizontal(|ui| {
//                     ui.label(RichText::new("> ").color(dim));
//                     let edit = ui.add(
//                         TextEdit::singleline(&mut self.query)
//                             .hint_text("Search Collections...")
//                             .frame(Frame::NONE)
//                             .desired_width(f32::INFINITY),
//                     );
//
//                     if self.focus_frame {
//                         edit.request_focus();
//                         self.focus_frame = false;
//                     }
//                 });
//             });
//     }
}

impl Screen for LaunchPagePanel {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        StripBuilder::new(ui)
            .size(Size::relative(0.7))
            .size(Size::remainder())
            .horizontal(|mut strip| {
                strip.cell(|ui| {
                    // self.selector_ui(ui);
                });
                strip.cell(|ui| {
                    // self.info_ui(ui);
                });
            });

        return Vec::new();
    }
}
