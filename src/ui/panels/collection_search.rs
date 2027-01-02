use std::{path::{Path, PathBuf}, sync::Arc, time::Duration};

use anyhow::bail;
use chrono::SecondsFormat::Secs;
use egui::{Align, Button, CornerRadius, CursorIcon, FontId, Layout, Rect, RichText, Stroke, Vec2, debug_text::print, vec2};
use elegance::{BadgeTone, Toast};
use resvg::usvg::tiny_skia_path::Scalar;

use crate::ui::{Widget::{self, SearchBar}, panels::Screen, theme::Theme};

pub struct CollectionSearch {
    theme: Arc<Theme>,

    search_bar: SearchBar,
    query: String,

    open: Option<PathBuf>,
    new: Option<PathBuf>,
}

impl CollectionSearch {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            search_bar: Widget::SearchBar::new(theme.clone()),
            theme,
            query: String::new(),
            open: None,
            new: None,
        }
    }

    fn button(&self, ui: &mut egui::Ui, label: &str, size: Vec2) -> egui::Response {
        let colors = &self.theme.colors;
        return ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            for (state, fill, border) in [
                (&mut widgets.inactive, colors.surface, colors.border_subtle),
                (&mut widgets.hovered, colors.surface_raised, colors.border),
                (&mut widgets.active, colors.surface_raised, colors.accent),
            ] {
                state.weak_bg_fill = fill;
                state.bg_stroke = Stroke::new(1.0, border);
                state.corner_radius = CornerRadius::same(10);
                state.expansion = 0.0;
            }
            ui.spacing_mut().button_padding.x = 14.0;
 
            ui.add(
                Button::new(RichText::new(label)
                    .size(self.theme.typography.button)
                    .color(colors.text))
                    .min_size(size),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
        }).inner;
    }

    /// take ownership of current query
    pub fn consume_query(&mut self) -> Option<String> {
        if self.query.is_empty() {
            return None;
        }
        return Some(std::mem::take(&mut self.query));
    }

    pub fn valid_database(dir: &Path) -> anyhow::Result<()> {
        let metadata = dir.join(".mosaic");
        if !metadata.is_dir() {
            bail!(
                "{} is not a collection (no .mosaic folder)", 
                dir.display()
            );
        }

        let db = metadata.join("mosaic.db");
        if !db.is_file() {
            bail!(
                "{} is not registered (mosaic.db not found)",
                dir.display()
            );
        }

        return Ok(());
    }
}

impl Screen for CollectionSearch {
    fn ui(&mut self, ui: &mut egui::Ui) {
        const ROW_HEIGHT: f32 = 40.0;

        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), ROW_HEIGHT), 
            Layout::right_to_left(Align::Center), 
            |ui| {
            
            ui.spacing_mut().item_spacing.x = 8.0;

            if self.button(ui, "Open Collection", vec2(0.0, ROW_HEIGHT)).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .pick_folder()
                {
                    match Self::valid_database(&path) {
                        Ok(_) => self.open = Some(path),
                        Err(e) => {
                            Toast::new("Failed to Open Collection")
                                .tone(BadgeTone::Danger)
                                .description(format!("{e:#}, please create \"New Collection\""))
                                .duration(Duration::from_secs(3))
                                .show(ui.ctx());
                        }
                    }
                }
            }
            if self.button(ui, "New Collection", vec2(0.0, ROW_HEIGHT)).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Collection", &["collection"])
                    .set_file_name("untitled.collection")
                    .save_file()
                {
                    self.new = Some(path);
                }
            }

            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let width = ui.available_width().clamp(0.0, 500.0);
                if self.search_bar.ui(ui, vec2(width, ROW_HEIGHT)).changed() {
                    self.query = self.search_bar.query().to_string();
                }
            });
        });
    }
}
