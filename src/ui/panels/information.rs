use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use chrono::NaiveDate;
use egui::{Align, Layout, Vec2};
use elegance::{Accent, Button, ButtonSize, Drawer, DrawerSide, TagInput, TextInput};

use crate::{data::{entry::entry_data::{EntryInfo, EntryMetadata}, tag::TagCache}, media::icons::{IconCache, IconList}, ui::{Widget, panels::{Screen, widgets::EditableLabel}, theme::Theme}};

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
}

impl Information {
    pub fn new(
        theme: Arc<Theme>, 
        icon_cache: Rc<RefCell<IconCache>>,
    ) -> Self {
        return Self {
            // file_name_label: String::from("Marco Pierre White"),
            // creator_label: String::from("MarcoYT"),
            // source_label: String::from("https://youtube.com/"),
            // entry_type: EntryType::VIDEO,
            // date_added: NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(),
            // metadata: EntryMetadata::Video { duration: Duration::from_secs(4523) },
            // total_views: 192,
            // tags: vec!["aesthetic".into(), "food".into(), "review".into()],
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
        let creator = info.get_creator().unwrap_or("No Creator");
        let source = info.get_source();

        let tags = self.tag_cache.as_ref()
            .map(|cache| {
                info.get_tags_as_vec_string(&cache.borrow())
            })
            .unwrap_or_default();

        ui.vertical(|ui| {
            let label_size = egui::vec2(ui.available_width(), 36.0);
            ui.spacing_mut().item_spacing.y = 14.0;

            if self.draft.is_some() {
                self.show_edit_drawer(ui);
            }

            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(file_name)
                                .size(15.0)
                                .strong(),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );

                    let response = ui.add(
                        egui::Image::new(
                            egui::include_image!("../../../res/icons/default.svg")
                        )
                        .fit_to_exact_size(egui::vec2(20.0, 20.0))
                        .sense(egui::Sense::click()),
                    );

                    if response.clicked() {
                        self.draft = Some(InformationDraft {
                            file_name: file_name.to_string(),
                            creator: creator.to_string(),
                            source: source.unwrap_or("No Source").to_string(),
                            tags: tags.clone(),
                        });
                    }
                });
            });

            ui.separator();

            ui.add(Widget::IconLabel::new(
                &self.theme,
                creator.to_string(),
                self.icon_cache.borrow_mut().get(
                    ui.ctx(),
                    IconList::DASHBOARD,
                    label_size.y,
                ),
                label_size,
                egui::Margin::ZERO,
                false,
            ));

            ui.add_space(4.0);

            if let Some(source) = source {
                ui.add(Widget::HyperlinkIconLabel::new(
                    &self.theme,
                    source,
                    source,
                    self.icon_cache.borrow_mut().get(
                        ui.ctx(),
                        IconList::DASHBOARD,
                        label_size.y,
                    ),
                    label_size,
                    egui::Margin::ZERO,
                    false,
                ));
            } else {
                ui.add(Widget::IconLabel::new(
                    &self.theme,
                    "No Source".to_string(),
                    self.icon_cache.borrow_mut().get(
                        ui.ctx(),
                        IconList::DASHBOARD,
                        label_size.y,
                    ),
                    label_size,
                    egui::Margin::ZERO,
                    false,
                ));
            }

            ui.add_space(4.0);

            ui.add(Widget::IconLabel::new(
                &self.theme,
                metadata.get_type_name(),
                self.icon_cache.borrow_mut().get(
                    ui.ctx(),
                    IconList::DASHBOARD,
                    label_size.y,
                ),
                label_size,
                egui::Margin::ZERO,
                false,
            ));

            ui.add_space(4.0);

            ui.add(Widget::IconLabel::new(
                &self.theme,
                metadata.get_file_type(),
                self.icon_cache.borrow_mut().get(
                    ui.ctx(),
                    IconList::DASHBOARD,
                    label_size.y,
                ),
                label_size,
                egui::Margin::ZERO,
                false,
            ));

            ui.add_space(4.0);

            ui.add(Widget::IconLabel::new(
                &self.theme,
                metadata.get_created().unwrap_or_else(|| "Unknown".into()),
                self.icon_cache.borrow_mut().get(
                    ui.ctx(),
                    IconList::DASHBOARD,
                    label_size.y,
                ),
                label_size,
                egui::Margin::ZERO,
                false,
            ));

            ui.add_space(4.0);

            ui.add(Widget::IconLabel::new(
                &self.theme,
                info.total_views.to_string(),
                self.icon_cache.borrow_mut().get(
                    ui.ctx(),
                    IconList::DASHBOARD,
                    label_size.y,
                ),
                label_size,
                egui::Margin::ZERO,
                false,
            ));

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
                    }

                    for (i, tag) in tags.iter().enumerate() {
                        let response = ui.add(
                            Widget::SlimButton::new(tag, self.theme.clone())
                        );

                        if response.clicked() {
                            self.selected_tag = i as i32;
                        }
                    }
                });
            });
        });
    }
}
