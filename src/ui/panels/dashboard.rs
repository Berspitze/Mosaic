use std::{path::Path, sync::Arc};

use egui_extras::{Size, StripBuilder};

use crate::{database::entry::Entry, ui::{panels::{Screen, page_selector::PageSelector, search}, theme::Theme}};
use super::{sidebar, preview, information};

pub enum DashboardState {
    
}

/// Entry into the app's collection
/// handles visualizing all details and obtain interactive information
///
pub struct Dashboard {
    search_bar: search::Header,

    page_selector: PageSelector,
    
    theme: Arc<Theme>,
    width: f32,
    height: f32,
}

impl Dashboard {
    pub fn new(width: f32, height: f32, theme: Arc<Theme>) -> Self {
        return Self {
            search_bar: search::Header::new(theme.clone()),
            page_selector: PageSelector::new(theme.clone()),
            theme,
            width,
            height,
        };
    }
}

impl Screen for Dashboard {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        let path = Path::new("test");

        StripBuilder::new(ui)
            .size(Size::relative(0.12))
            .size(Size::relative(0.7))
            .size(Size::remainder())
            .horizontal(|mut strip| {
                strip.cell(|ui| sidebar::show(ui, Entry::new(crate::database::entry::EntryType::VIDEO, path)));
                strip.strip(|builder| {
                    builder
                        .size(Size::exact((self.height * 0.1).clamp(90.0, 200.0)))
                        .size(Size::remainder())
                        .size(Size::exact(50.0))
                        .vertical(|mut strip| {
                            strip.cell(|ui| { 
                                let _ = self.search_bar.ui(ui); 
                            });
                            strip.cell(|ui| {
                                preview::show(ui);
                            });
                            strip.cell(|ui| { 
                                let _ = self.page_selector.ui(ui); 
                            });
                        });
                });
                strip.cell(|ui| information::show(ui));
            });

        return Vec::new();
    }
}

/*

        egui::Panel::left("sidebar")
            .exact_size(self.width * 0.12)
            .resizable(false)
            .show(ui, |ui| {
                sidebar::show(
                    ui, 
                    Entry::new(crate::database::entry::EntryType::VIDEO, path)
                );
            });

        egui::Panel::right("information")
            .exact_size(self.width * 0.18)
            .resizable(false)
            .show(ui, |ui| {
                information::show(ui);
            });

        egui::CentralPanel::default().show(ui, |ui| {
            let search_height = self.height * 0.1;
            let preview_height = self.height * 0.8;
            let page_selector = self.height - search_height - preview_height;

            // Search bar
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), search_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let _ = self.search_bar.ui(ui);
                },
            );

            // Preview takes remaining space
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), preview_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    preview::show(ui);
                },
            );

            // Page selector
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), page_selector),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let _ = self.page_selector.ui(ui);
                },
            );
        });
*/
