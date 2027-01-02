use std::cell::{RefCell};
use std::rc::Rc;
use std::sync::Arc;

use egui::{vec2};

use crate::config::collections::CollectionMetadata;
use crate::media::icons::{IconCache};
use crate::ui::Widget::{self};
use crate::ui::panels::Screen;
use crate::ui::theme::Theme;



pub struct CollectionsList {
    theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,

    pub collections: Vec<CollectionMetadata>,
    selected: Option<usize>,
}

impl CollectionsList {
    pub fn new(theme: Arc<Theme>, icon_cache: Rc<RefCell<IconCache>>) -> Self {
        let collection = Self {
            theme,
            icon_cache,
            collections: Vec::new(),
            selected: None,
        };

        return collection;
    }
}

impl Screen for CollectionsList {
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            for (index, item) in self.collections.iter().enumerate() {
                let name = item.path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let response = ui.add(Widget::CollectionItem::new(
                    &self.theme,
                    name,
                    item.path.to_string_lossy(),
                    vec2(ui.available_width(), 60.0),
                ));

                if response.clicked() {
                    self.selected = Some(index);
                }
            }
        });
    }
}
