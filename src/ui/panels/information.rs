use std::{path::PathBuf, sync::Arc, time::Duration};

use chrono::NaiveDate;
use egui::{Layout, Vec2};

use crate::{database::entry::{Entry, EntryMetadata, EntryType}, ui::{panels::{Screen, widgets::EditableLabel}, theme::Theme}};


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
}

impl Screen for Information {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 14.0;

            // Title
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&self.file_name_label)
                        .size(15.0)
                        .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Wrap),
            );

            ui.separator();

            // data
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/video.svg"), 
                &self.creator_label
            );

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::Image::new(
                    egui::include_image!("../../../res/icons/video.svg"))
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
                egui::include_image!("../../../res/icons/video.svg"), 
                &self.entry_type.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/video.svg"), 
                &self.date_added.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/video.svg"), 
                &self.metadata.to_string()
            );

            ui.add_space(4.0);
            Information::details_ui(
                ui, 
                egui::include_image!("../../../res/icons/video.svg"), 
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

        return Vec::new();
    }
}
