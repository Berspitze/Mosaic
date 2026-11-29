use std::{collections::BTreeSet, sync::Arc};

use eframe::egui::{
    vec2, Align2, FontId, Frame, Margin, Response, Sense,
};
use egui::{Align, Color32, CornerRadius, CursorIcon, Layout, RichText, Stroke, StrokeKind, TextFormat, collapsing_header::CollapsingState, pos2, text::LayoutJob};
use elegance::{Accent, Button, glyphs};

use crate::{database::entry::Entry, ui::{panels::Screen, theme::Theme}};

struct TagInfo {
    pub name: String,
    pub count: u32
}

pub struct Navigation {
    theme: Arc<Theme>,
    tags: Vec<TagInfo>,
    selected_tags: BTreeSet<String>,
}

impl Navigation {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            theme,
            tags: vec![
                TagInfo{ name: "Favorites".to_string(), count: 24 },
                TagInfo{ name: "Photography".to_string(), count: 128 },
                TagInfo{ name: "Wallpapers".to_string(), count: 56 },
                TagInfo{ name: "Nature".to_string(), count: 32 },
                TagInfo{ name: "Architecture".to_string(), count: 17 },
                TagInfo{ name: "Videos".to_string(), count: 8 },
            ],
            selected_tags: BTreeSet::new(),
        };
    }

    pub fn set_active_tags(&mut self, tags: Vec<String>) {
        self.selected_tags = tags.into_iter().collect();
    }

    pub fn toggle_tag(&mut self, name: &str) {
        if !self.selected_tags.remove(name) {
            self.selected_tags.insert(name.to_string());
        }
    }

    pub fn is_active(&self, name: &str) -> bool {
        self.selected_tags.contains(name)
    }

    pub fn selected_tags(&self) -> impl Iterator<Item = &String> {
        self.selected_tags.iter()
    }

    fn show_tags(&mut self, ui: &mut egui::Ui) {
        let mut clicked_tag: Option<String> = None;

        ui.vertical(|ui| {
            for tag in &self.tags {
                let active = self.selected_tags.contains(&tag.name);
                let width = ui.available_width();
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(width, 25.0),
                    egui::Sense::click(),
                );

                if response.clicked() {
                    clicked_tag = Some(tag.name.clone());
                }

                // Background on hover / selection
                if response.hovered() || active {
                    ui.painter().rect_filled(
                        rect,
                        6.0,
                        if active {
                            ui.visuals().selection.bg_fill
                        } else {
                            ui.visuals().widgets.hovered.bg_fill
                        },
                    );
                }

                let center_y = rect.center().y;

                // Active indicator
                // ui.painter().circle_filled(
                //     egui::pos2(rect.left() + 8.0, center_y),
                //     4.0,
                //     if active {
                //         ui.visuals().selection.stroke.color
                //     } else {
                //         ui.visuals().weak_text_color()
                //     },
                // );

                // Tag name
                let tag_name = tag.name.clone();

                ui.painter().text(
                    egui::pos2(rect.left() + 6.0, center_y),
                    egui::Align2::LEFT_CENTER,
                    tag_name,
                    egui::FontId::proportional(11.0),
                    ui.visuals().text_color(),
                );

                // Count
                ui.painter().text(
                    egui::pos2(rect.right() - 10.0, center_y),
                    egui::Align2::RIGHT_CENTER,
                    tag.count.to_string(),
                    egui::FontId::proportional(10.0),
                    ui.visuals().weak_text_color(),
                );
            }
        });

        if let Some(name) = clicked_tag {
            self.toggle_tag(&name);
        }
    }
}

impl Screen for Navigation {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
let id = ui.make_persistent_id("tags_header");
let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);

ui.horizontal(|ui| {
    state.show_toggle_button(ui, |ui, openness, response| {
        let visuals = ui.style().interact(response);
        let rect = response.rect;
        let rect = egui::Rect::from_center_size(
            rect.center(),
            egui::vec2(rect.width(), rect.height()) * 0.75,
        );
        let rect = rect.expand(visuals.expansion);
        let mut points = vec![rect.left_top(), rect.right_top(), rect.center_bottom()];
        let rotation = egui::emath::Rot2::from_angle(
            egui::remap(openness, 0.0..=1.0, -std::f32::consts::TAU / 4.0..=0.0),
        );
        for p in &mut points {
            *p = rect.center() + rotation * (*p - rect.center());
        }
        ui.painter().add(egui::Shape::convex_polygon(
            points,
            visuals.fg_stroke.color,
            egui::Stroke::NONE,
        ));
    });

    if ui
        .add(egui::Label::new("Tags").sense(egui::Sense::click()))
        .clicked()
    {
        state.toggle(ui);
    }
});

state.show_body_unindented(ui, |ui| {
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        ui.vertical(|ui| self.show_tags(ui));
    });
});

state.store(ui.ctx());



        return Vec::new();
    }
}
