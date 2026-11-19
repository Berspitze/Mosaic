use std::sync::Arc;

use crate::gui::panels::Screen;
use crate::gui::theme::Theme;
use crate::gui::panels::launch_page::LaunchPagePanel;

mod theme;
mod panels;

#[allow(non_camel_case_types)]
pub enum ActivePanelState {
    LAUNCH_PAGE_PANEL,
    DASHBOARD_PANEL,
}

pub struct GUI {
    pub theme: Arc<Theme>,
    pub state: ActivePanelState,

    // panels
    launch_page_panel: LaunchPagePanel,
}

impl GUI {
    pub fn new() -> Self {
        let theme = Arc::new(Theme::dark());

        return Self {
            theme: theme.clone(),
            state: ActivePanelState::DASHBOARD_PANEL,

            launch_page_panel: LaunchPagePanel::new(theme.clone()),
        };
    }


    pub fn ui(&mut self, ui: &mut egui::Ui) -> Vec<panels::UiCommand> {
        match self.state {
            ActivePanelState::LAUNCH_PAGE_PANEL => self.launch_page_panel.ui(ui),
        }
    }
}
