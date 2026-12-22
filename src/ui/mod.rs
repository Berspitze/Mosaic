use std::path::Path;
use std::sync::Arc;

use crate::ui::panels::Screen;
use crate::ui::panels::dashboard::Dashboard;
use crate::ui::theme::Theme;

mod theme;
mod panels;

pub struct UI {
    pub theme: Arc<Theme>,

    // panels
    dashboard: Dashboard,

    width: f32,
    height: f32,
}

impl UI {
    pub fn new(ctx: &egui::Context, width: f32, height: f32) -> Self {
        let theme = Arc::new(Theme::default());
        theme.apply(ctx);
        let _ = theme.setup_fonts(
            ctx,
            Path::new("../../res/fonts/Inter_18pt-Regular.ttf"),
            Path::new("../../res/fonts/Inter_18pt-SemiBold.ttf"),
        );

        return Self {
            dashboard: Dashboard::new(ctx, width, height, theme.clone()),
            theme: theme,

            width,
            height,
        };
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {

        // if self.dashboard.consume_back_to_collection() {
        //     self.state = ActivePanelState::LAUNCH_PAGE_PANEL;
        // }
        //
        // match self.state {
        //     ActivePanelState::LAUNCH_PAGE_PANEL => self.launch_page_panel.ui(ui),
        //     ActivePanelState::DASHBOARD_PANEL => self.dashboard.ui(ui),
        // };
        //
        self.dashboard.ui(ui);
    }
}
