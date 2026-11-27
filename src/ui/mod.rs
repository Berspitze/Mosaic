use std::sync::Arc;

use crate::ui::panels::Screen;
use crate::ui::panels::dashboard::Dashboard;
use crate::ui::theme::Theme;
use crate::ui::panels::launch_page::LaunchPagePanel;

mod theme;
mod panels;

#[allow(non_camel_case_types)]
pub enum ActivePanelState {
    LAUNCH_PAGE_PANEL,
    DASHBOARD_PANEL,
}

pub struct UI {
    pub theme: Arc<Theme>,
    pub state: ActivePanelState,

    // panels
    launch_page_panel: LaunchPagePanel,
    dashboard: Dashboard,
}

impl UI {
    pub fn new() -> Self {
        let theme = Arc::new(Theme::dark());

        return Self {
            theme: theme.clone(),
            state: ActivePanelState::DASHBOARD_PANEL,

            launch_page_panel: LaunchPagePanel::new(theme.clone()),
            dashboard: Dashboard::new(theme.clone()),
        };
    }


    pub fn ui(&mut self, ui: &mut egui::Ui) -> Vec<panels::UiCommand> {
        match self.state {
            ActivePanelState::LAUNCH_PAGE_PANEL => self.launch_page_panel.ui(ui),
            ActivePanelState::DASHBOARD_PANEL => self.dashboard.ui(ui),
        };

        return Vec::new();
    }
}
