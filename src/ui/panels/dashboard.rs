use std::{path::Path, sync::Arc};

use egui_extras::{Size, StripBuilder};

use crate::{database::entry::Entry, ui::{panels::{Screen, search}, theme::Theme}};
use super::{sidebar, preview, information};

pub enum DashboardState {
    
}

/// Entry into the app's collection
/// handles visualizing all details and obtain interactive information
///
pub struct Dashboard {
    search_bar: search::Header,
    
    theme: Arc<Theme>,
}

impl Dashboard {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            search_bar: search::Header::new(theme.clone()),
            theme,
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
                        .size(Size::relative(0.1))
                        .size(Size::remainder())
                        .vertical(|mut strip| {
                            strip.cell(|ui| { let _ = self.search_bar.ui(ui); });
                            strip.cell(|ui| preview::show(ui));
                        });
                });
                strip.cell(|ui| information::show(ui));
            });

        return Vec::new();
    }
}
