use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use crate::data::collection::Collection;
use crate::media::icons::IconCache;
use crate::ui::panels::Screen;
use crate::ui::panels::dashboard::Dashboard;
use crate::ui::theme::Theme;

mod theme;
mod panels;
#[allow(non_snake_case)]
pub mod Widget;

#[allow(non_camel_case_types)]
pub enum AppViewState {
    ALL_MEDIA,
    COLLECTIONS,
    SETTINGS,
}

pub struct UI {
    pub theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,
    active_collection: Option<Rc<RefCell<Collection>>>,

    // panels
    dashboard: Dashboard,
    state: AppViewState,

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
        let icon_cache = Rc::new(RefCell::new(IconCache::new(ctx)));

        return Self {
            dashboard: Dashboard::new(
                ctx, 
                width, 
                height, 
                theme.clone(),
                icon_cache.clone(),
            ),
            state: AppViewState::COLLECTIONS,

            theme: theme,
            icon_cache: icon_cache,
            active_collection: None,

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
