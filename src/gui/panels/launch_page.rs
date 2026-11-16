use std::{path::PathBuf, sync::Arc};

use eframe::egui_wgpu::winit;
use egui::{CornerRadius, Frame, Margin, RichText, TextEdit};
use egui_extras::{Size, StripBuilder};

use crate::gui::{panels::Screen, theme::Theme};

/// For selecting database to utilize for Mosaic
/// Saves paths to recently used ones, otherwise open
pub struct LaunchPagePanel {
    projects: Vec<PathBuf>,
    query: String,
    preview: Option<usize>, // preview indexes into projects
    status: String,
    focus_frame: bool,

    theme: Arc<Theme>,
}

impl LaunchPagePanel {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            projects: vec![
                PathBuf::from("/Volumes/ExternalDrive"),
                PathBuf::from("/Users/bearn/Documents/TestGallery/"),
            ],
            query: String::new(),
            preview: None,
            status: String::new(),
            focus_frame: true,
            theme,
        };
    }

    // ----- UI -----
    pub fn status_bar_ui(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(self.theme.panel)
            .inner_margin(Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let msg = if self.status.is_empty() {
                        "↑ ↓ navigate   ·   Enter open   ·   Esc clear search"
                    } else {
                        &self.status
                    };

                    ui.label(RichText::new(msg).size(12.0).color(self.theme.text));
                });
            });
    }

    pub fn info_ui(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(self.theme.panel)
            .corner_radius(self.theme.corner_radius())
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height());


            });
    }

    pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
        let text = self.theme.text;
        let dim = text.gamma_multiply(0.6);


        ui.add_space(8.0);
        ui.label(RichText::new("Collections").size(26.0).strong().color(text));
        Frame::new()
            .fill(self.theme.panel)
            .corner_radius(self.theme.corner_radius())
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("> ").color(dim));
                    let edit = ui.add(
                        TextEdit::singleline(&mut self.query)
                            .hint_text("Search Collections...")
                            .frame(Frame::NONE)
                            .desired_width(f32::INFINITY),
                    );

                    if self.focus_frame {
                        edit.request_focus();
                        self.focus_frame = false;
                    }
                });
            });
    }
}

impl Screen for LaunchPagePanel {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        StripBuilder::new(ui)
            .size(Size::relative(0.9))
            .size(Size::remainder())
            .vertical(|mut strip| {
                strip.strip(|builder| {
                    builder.size(Size::relative(0.7)).size(Size::remainder())
                        .horizontal(|mut strip| {
                            strip.cell(|ui| {
                                self.selector_ui(ui);
                            });
                            strip.cell(|ui| {
                                self.info_ui(ui);
                            });
                        });
                });
                strip.cell(|ui| {
                    self.status_bar_ui(ui);
                });
            });

        return Vec::new();
    }
}
