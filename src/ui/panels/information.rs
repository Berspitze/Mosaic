use std::{path::PathBuf, sync::Arc, time::Duration};

use chrono::NaiveDate;
use egui::{Align, Layout, Vec2};
use elegance::{Accent, Button, ButtonSize, Drawer, DrawerSide, TagInput, TextInput};

use crate::{database::entry::{Entry, EntryMetadata, EntryType}, ui::{panels::{Screen, widgets::EditableLabel}, theme::Theme}};

// for editing information
#[derive(Debug)]
struct InformationDraft {
    file_name: String,
    creator: String,
    source: String,
    tags: Vec<String>,
}

pub struct Information {
    file_name_label: String,
    creator_label: String,
    source_label: String,
    entry_type: EntryType,
    date_added: NaiveDate,
    metadata: EntryMetadata,
    total_views: i64,

    tags: Vec<String>,
    selected_tag: i32,

    edit_requested: bool,
    draft: Option<InformationDraft>,

    theme: Arc<Theme>,
}

impl Information {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            theme,
            file_name_label: String::from("Marco Pierre White"),
            creator_label: String::from("MarcoYT"),
            source_label: String::from("https://youtube.com/"),
            entry_type: EntryType::VIDEO,
            date_added: NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(),
            metadata: EntryMetadata::Video { duration: Duration::from_secs(4523) },
            total_views: 192,
            tags: vec!["aesthetic".into(), "food".into(), "review".into()],
            selected_tag: -1,
            draft: None,
            edit_requested: false,
        };
    }

    pub fn update_information(&mut self, entry: Entry) {
        self.file_name_label = String::from(
            entry.path.file_name().unwrap().to_str().unwrap()
        );
        self.entry_type = entry.entry_type;
        self.date_added = entry.date_added;
        self.metadata = entry.metadata.clone();
        self.total_views = entry.total_views;
        self.tags = entry.tags.clone();
        self.creator_label = entry.creator.clone();
        self.source_label = entry.source.clone();
    }

    pub fn consume_information_draft(&mut self) -> Option<InformationDraft> {
        if !self.edit_requested {
            return None;
        }

        self.edit_requested = false;
        return self.draft.take();
    }

    pub fn consume_selected_flag(&mut self) -> Option<&str> {
        if self.selected_tag != -1 {
            let s = self.selected_tag as usize;
            self.selected_tag = -1;
            return self.tags.get(s).map(String::as_str);
        }
        return None;
    }

    fn tag_chip(ui: &mut egui::Ui, tag: &str) {
        egui::Frame::new()
            .fill(ui.visuals().widgets.inactive.bg_fill)
            .corner_radius(16.0)
            .inner_margin(egui::Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(tag)
                        .size(12.0)
                        .color(ui.visuals().text_color()),
                );
            });
    }

    fn details_ui(
        ui: &mut egui::Ui, 
        icon_path: egui::ImageSource<'static>,
        text: &str,
    ) {
        ui.horizontal(|ui| {
            ui.add(egui::Image::new(icon_path)
                .fit_to_exact_size(egui::vec2(20.0, 20.0))
            );

            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .size(12.0)
                        .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Wrap),
            );
        });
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

        // let mut save = false;
        // let mut cancel = false;
        //
        // elegance::Drawer::new("edit_information", &mut true)
        //     .side(elegance::DrawerSide::Left)
        //     .width(420.0)
        //     .title("Edit information")
        //     .close_on_escape(cancel)
        //     .show(ctx, |ui| {
        //         egui::ScrollArea::vertical().show(ui, |ui| {
        //             ui.label("General");
        //
        //             ui.add(
        //                 egui::TextEdit::singleline(&mut draft.file_name)
        //                     .hint_text("Filename"),
        //             );
        //
        //             ui.add(
        //                 egui::TextEdit::singleline(&mut draft.creator)
        //                     .hint_text("Creator"),
        //             );
        //
        //             ui.add(
        //                 egui::TextEdit::singleline(&mut draft.source)
        //                     .hint_text("Source URL"),
        //             );
        //
        //             ui.separator();
        //
        //             ui.allocate_ui(egui::vec2(360.0, 0.0), |ui| {
        //                 TagInput::new("r_ti_skills", &mut draft.tags)
        //                     .label("Tags")
        //                     .placeholder("Add a tag...")
        //                     .accent(Accent::Purple)
        //                     .show(ui);
        //             });
        //         });
        //
        //         ui.separator();
        //
        //         ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
        //
        //             ui.horizontal(|ui| {
        //                 if ui.button("Cancel").clicked() {
        //                     cancel = true;
        //                 }
        //
        //                 ui.with_layout(
        //                     egui::Layout::right_to_left(egui::Align::Center),
        //                     |ui| {
        //                         if ui.button("Save").clicked() {
        //                             save = true;
        //                         }
        //                     },
        //                 );
        //             });
        //         });
        //
        //     });
        //
        // if save {
        //     self.edit_requested = true;
        // }
        //
        // if cancel {
        //     self.draft = None;
        // }
    }
}

impl Screen for Information {
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 14.0;

            if self.draft.is_some() {
                self.show_edit_drawer(ui);
            }

            // Title
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&self.file_name_label)
                                .size(15.0)
                                .strong(),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );

                    let response = ui.add(egui::Image::new(
                        // egui::include_image!("../../../res/icons/edit.svg"))
                        egui::include_image!("../../../res/icons/default.svg"))
                        .fit_to_exact_size(egui::vec2(20.0, 20.0))
                        .sense(egui::Sense::click())
                    );

                    if response.clicked() {
                        self.draft = Some(InformationDraft {
                            file_name: self.file_name_label.clone(),
                            creator: self.creator_label.clone(),
                            source: self.source_label.clone(),
                            tags: self.tags.clone(),
                        });
                    }
                });
            });


            ui.separator();

            // data
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/default.svg"), 
                &self.creator_label
            );

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::Image::new(
                    egui::include_image!("../../../res/icons/default.svg"))
                    .fit_to_exact_size(egui::vec2(20.0, 20.0))
                );

                ui.hyperlink_to(
                    egui::RichText::new(&self.source_label)
                        .size(12.0)
                        .strong(),
                    &self.source_label,
                );
            });

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/default.svg"), 
                &self.entry_type.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/default.svg"), 
                &self.date_added.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/default.svg"), 
                &self.metadata.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/default.svg"), 
                &self.total_views.to_string()
            );

            // Primary tags
            // self.show_tags(ui);


            // Metadata
            // self.show_metadata(ui);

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
                    for (i, tag) in self.tags.iter().enumerate() {
                        let response = ui.add(
                            elegance::Button::new(tag)
                                .size(elegance::ButtonSize::Small)
                                .accent(elegance::Accent::Blue),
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
