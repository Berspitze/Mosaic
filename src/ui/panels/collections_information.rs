use std::{cell::RefCell, rc::Rc, sync::Arc};

use egui::{Align, Layout, Margin};
use elegance::{Accent, Button, ButtonSize, Drawer, DrawerSide, TagInput, TextInput};

use crate::{data::{entry::entry_data::{EntryInfo, EntryMetadata}, tag::TagCache}, media::icons::{IconCache, IconList}, ui::{Widget, panels::Screen, theme::Theme}};

pub struct CollectionsInformation {
    entry: Option<Rc<RefCell<(EntryMetadata, EntryInfo)>>>,
    selected_tag: i32,

    edit_requested: bool,

    theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,
}

impl CollectionsInformation {
    pub fn new(
        theme: Arc<Theme>, 
        icon_cache: Rc<RefCell<IconCache>>,
    ) -> Self {
        return Self {
            entry: None,
            selected_tag: -1,
            edit_requested: false,
            theme,
            icon_cache,
        };
    }

    pub fn set_entry(&mut self, entry: Rc<RefCell<(EntryMetadata, EntryInfo)>>) {
        self.entry = Some(entry);
    }
}

impl Screen for CollectionsInformation {
    fn ui(&mut self, ui: &mut egui::Ui) {
        // let (metadata, info) = self.entry
        //     .as_ref()
        //     .and_then(|entry| entry.try_borrow().ok())
        //     .map(|entry| (entry.0.clone(), entry.1.clone()))
        //     .unwrap_or_default();
        //
        // let file_name = metadata.get_file_name().unwrap_or("Unknown");

        ui.vertical(|ui| {
            let label_size = egui::vec2(ui.available_width(), 36.0);
            ui.spacing_mut().item_spacing.y = 14.0;

            ui.add_space(4.0);

            // ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            //     ui.add(
            //         egui::Label::new(
            //             egui::RichText::new("Thing")
            //                 .size(15.0)
            //                 .strong(),
            //         )
            //         .wrap_mode(egui::TextWrapMode::Wrap),
            //     );
            // });
            //

            ui.separator();
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "No Description", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));

            ui.add_space(4.0);
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "Path", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "Status", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "Media Item", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "Size", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);
            ui.add(Widget::IconLabel::new(
                &self.theme, 
                "Last Access", 
                self.icon_cache.borrow().get(IconList::COLLECTIONS), 
                label_size, 
                Margin::same(8), 
                None,
            ));

            ui.add_space(4.0);

        });
    }
}
