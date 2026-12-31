use std::cell::{RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use egui::Color32;

use crate::media::icons::{IconCache, IconList};
use crate::ui::Widget::{self, CollectionItem};
use crate::ui::panels::Screen;
use crate::ui::theme::Theme;

pub struct CollectionViewMetadata {
    pub name: String,
    pub path: PathBuf,
}

pub struct CollectionsList {
    theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,

    collections: Vec<CollectionViewMetadata>,
    selected: Option<usize>,
}

impl CollectionsList {
    pub fn new(theme: Arc<Theme>, icon_cache: Rc<RefCell<IconCache>>) -> Self {
        let mut collection = Self {
            theme,
            icon_cache,
            collections: Vec::new(),
            selected: None,
        };

        collection.test();

        return collection;
    }

    fn test(&mut self) {
        self.collections = vec![
            CollectionViewMetadata {
                name: "Computer Science Books".to_string(),
                path: PathBuf::from("~/Documents/Books/Computer Science"),
            },
            CollectionViewMetadata {
                name: "Music Library".to_string(),
                path: PathBuf::from("~/Music/Library"),
            },
            CollectionViewMetadata {
                name: "Movies".to_string(),
                path: PathBuf::from("~/Videos/Movies"),
            },
            CollectionViewMetadata {
                name: "Photography".to_string(),
                path: PathBuf::from("~/Pictures/Photography"),
            },
        ];
    }
}

impl Screen for CollectionsList {
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.heading("Recent Collections");

            ui.add_space(12.0);

            for (index, item) in self.collections.iter().enumerate() {
                let response = ui.add(Widget::CollectionItem::new(
                    &self.theme,
                    &item.name,
                    item.path.to_string_lossy(),
                    self.icon_cache.borrow().get(IconList::COLLECTIONS),
                    Color32::from_rgb(255, 0, 0),
                ));

                if response.clicked() {
                    self.selected = Some(index);
                }
            }
        });
    }
}
