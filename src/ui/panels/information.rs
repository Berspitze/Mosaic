use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use egui::{Align, Layout, vec2};
use elegance::{Accent, Button, ButtonSize, Drawer, DrawerSide, TagInput, TextInput};

use crate::{data::{entry::entry_data::{EntryInfo, EntryMetadata}, tag::TagCache}, media::icons::{IconCache, IconList}, ui::{Widget::{self, EditableIconLabel, IconLabel}, panels::Screen, theme::Theme}};

// for editing information
#[derive(Debug)]
struct InformationDraft {
    file_name: String,
    creator: String,
    source: String,
    tags: Vec<String>,
}

pub struct Information {
    entry: Option<Rc<RefCell<(EntryMetadata, EntryInfo)>>>,
    selected_tag: i32,

    edit_requested: bool,
    draft: Option<InformationDraft>,

    theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,
    tag_cache: Option<Rc<RefCell<TagCache>>>,

    source_field: EditableIconLabel,
    metadata_field: EditableIconLabel,
    creation_date_field: EditableIconLabel,
}

impl Information {
    pub fn new(
        theme: Arc<Theme>, 
        icon_cache: Rc<RefCell<IconCache>>,
    ) -> Self {
        let source_field = EditableIconLabel::new(
            theme.clone(),
            "No Source",
            icon_cache.borrow_mut().get(IconList::SOURCE).clone(),
            egui::Margin::same(8),
            false,
        );
        let metadata_field = EditableIconLabel::new(
            theme.clone(),
            "No Metadata",
            icon_cache.borrow_mut().get(IconList::INFO).clone(),
            egui::Margin::same(8),
            false,
        );
        let creation_date_field = EditableIconLabel::new(
            theme.clone(),
            "No Creation Date",
            icon_cache.borrow_mut().get(IconList::CALENDAR).clone(),
            egui::Margin::same(8),
            false,
        );
        
        return Self {
            source_field,
            metadata_field,
            creation_date_field,

            entry: None,
            selected_tag: -1,
            draft: None,
            edit_requested: false,
            theme,
            icon_cache,
            tag_cache: None,
        };
    }

    pub fn set_entry(&mut self, entry: Rc<RefCell<(EntryMetadata, EntryInfo)>>) {
        self.entry = Some(entry);
    }

    fn show_edit_drawer(&mut self, ctx: &egui::Context) {
        let Some(draft) = self.draft.as_mut() else {
            return;
        };

        let mut form_cancel = false;
        Drawer::new("ref_drawer_form", &mut true)
            .side(DrawerSide::Left)
            .width(440.0)
            .title("Edit Information")
            .subtitle("Changes apply after save")
            .show(ctx, |ui| {
                let footer_h = 56.0;
                let body_h = (ui.available_height() - footer_h).max(0.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), body_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.add(
                                TextInput::new(&mut draft.file_name)
                                    .label("File name")
                                    .id_salt("drawer_file_name"),
                            );
                            ui.add(
                                TextInput::new(&mut draft.creator)
                                    .label("Creator")
                                    .id_salt("drawer_creator"),
                            );
                            ui.add(
                                TextInput::new(&mut draft.source)
                                    .label("Source")
                                    .id_salt("drawer_source"),
                            );
                            ui.add_space(10.0);

                            ui.allocate_ui(egui::vec2(360.0, 0.0), |ui| {
                                TagInput::new("r_ti_skills", &mut draft.tags)
                                    .label("Tags")
                                    .placeholder("Add a tag...")
                                    .accent(Accent::Purple)
                                    .show(ui);
                            });
                        });
                    },
                );
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(Button::new("Save Changes").outline().size(ButtonSize::Small))
                            .clicked()
                        {
                            self.edit_requested = true;
                        }

                        if ui
                            .add(Button::new("Cancel").outline().size(ButtonSize::Small))
                            .clicked()
                        {
                            form_cancel = true;
                        }
                    });
                });
            });

        if form_cancel {
            self.draft = None;
        }
    }
}

impl Screen for Information {
    fn ui(&mut self, ui: &mut egui::Ui) {
        let (metadata, info) = self.entry
            .as_ref()
            .and_then(|entry| entry.try_borrow().ok())
            .map(|entry| (entry.0.clone(), entry.1.clone()))
            .unwrap_or_default();

        let file_name = metadata.get_file_name().unwrap_or("Unknown");

        let tags = self.tag_cache.as_ref()
            .map(|cache| {
                info.get_tags_as_vec_string(&cache.borrow())
            })
            .unwrap_or_default();

        ui.vertical(|ui| {
            let label_size = egui::vec2(ui.available_width(), 36.0);
            ui.spacing_mut().item_spacing.y = 14.0;
            ui.add_space(ui.spacing().item_spacing.y + 3.0);

            ui.horizontal(|ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(file_name)
                                .size(15.0)
                                .color(self.theme.colors.text)
                                .strong(),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                });
            });

            ui.separator();
            self.source_field.ui(ui, label_size);
            ui.add_space(4.0);
            ui.add(IconLabel::new(
                &self.theme, 
                self.entry
                    .as_ref()
                    .map_or(
                        "No File Type".to_string(), 
                        |e| e.borrow().0.file_type.to_type_string()
                    ),
                self.icon_cache.borrow_mut().get(IconList::GENERIC_FILE),
                label_size, 
                egui::Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);
            self.metadata_field.ui(ui, label_size);
            ui.add_space(4.0);
            self.creation_date_field.ui(ui, label_size);
            ui.add_space(4.0);
            ui.add(IconLabel::new(
                &self.theme, 
                self.entry.as_ref().map_or(0, |e| e.borrow().1.total_views).to_string(),
                self.icon_cache.borrow_mut().get(IconList::VIEWS), 
                label_size, 
                egui::Margin::same(8), 
                None,
            ));
            ui.add_space(4.0);

            ui.separator();

            ui.add(
                egui::Label::new(
                    egui::RichText::new("Related Tags")
                        .size(12.0)
                        .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Wrap),
            );

            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);

                ui.horizontal_wrapped(|ui| {
                    if tags.is_empty() {
                        ui.label("No Tags");
                    } else {
                        for (i, tag) in tags.iter().enumerate() {
                            let response = ui.add(
                                Widget::SlimButton::new(tag, self.theme.clone())
                            );

                            if response.clicked() {
                                self.selected_tag = i as i32;
                            }
                        }
                    }
                });
            });
        });
    }
}
