use std::sync::Arc;

use egui_extras::{Size, StripBuilder};

use crate::ui::{panels::{Screen}, theme::Theme};
use super::{sidebar, preview, details};

pub enum DashboardState {
    
}

/// Entry into the app's collection
/// handles visualizing all details and obtain interactive information
///
pub struct Dashboard {
    theme: Arc<Theme>,
}

impl Dashboard {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            theme,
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
                strip.cell(|ui| sidebar::show(ui));
                strip.cell(|ui| preview::show(ui));
                strip.cell(|ui| details::show(ui));
            });

        return Vec::new();
    }
}
