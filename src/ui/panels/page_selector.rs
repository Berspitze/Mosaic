use std::sync::Arc;

use egui::{Align, Layout};

use crate::ui::{panels::Screen, theme::Theme};

pub struct PageSelector {
    pub active_page: usize, // active page is offset by 1
    pub total_entries: usize,
    pub entries_per_page: usize,

    pub theme: Arc<Theme>,
}

impl PageSelector {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            active_page: 1,
            total_entries: 1248,
            entries_per_page: 25,
            theme,
        };
    }

    pub fn page_button(
        &mut self,
        ui: &mut egui::Ui,
        page: usize,
        size: f32,
    ) {
        let active = self.active_page == page;

        let mut button = egui::Button::new(
            egui::RichText::new(page.to_string())
                .color(if active {
                    egui::Color32::WHITE
                } else {
                    ui.visuals().text_color()
                }),
        )
        .min_size(egui::vec2(size, size));

        if active {
            button = button.fill(ui.visuals().selection.bg_fill);
        }

        if ui.add(button).clicked() {
            self.active_page = page;
        }
    }

    fn visible_pages(&self) -> Vec<Option<usize>> {
        let total = self.total_entries.div_ceil(self.entries_per_page);
        let current = self.active_page;

        if total <= 7 {
            return vec![
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                Some(7),
            ];
        }

        if current > total - 2 {
            return vec![
                Some(1),
                None,
                Some(total - 2),
                Some(total - 1),
                Some(total),
            ];
        }
        
        if current <= 2 {
            return vec![
                Some(1),
                Some(2),
                Some(3),
                None,
                Some(total),
            ];
        }


        return vec![
            Some(1),
            None,
            Some(current - 1),
            Some(current),
            Some(current + 1),
            None,
            Some(total),
        ];
    }
}

impl Screen for PageSelector {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        // let spacing = ui.spacing();
        // let item_spacing = spacing.item_spacing;
        // let button_padding = spacing.button_padding;
        // let window_margin = spacing.window_margin;

        let size = ui.available_size();
        let padding = ui.spacing().item_spacing;
        let button_size = size.y - padding.y * 2.0;

        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                size,
                Layout::left_to_right(Align::Center), 
                |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Showing {}–{} of {} results",
                            (self.active_page - 1) * self.entries_per_page,
                            (self.active_page * self.entries_per_page)
                                .min(self.total_entries),
                            self.total_entries,
                        )).color(ui.visuals().weak_text_color())
                    );
                }
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                 // Next page
                let next = ui.add_enabled(
                    self.active_page < self.total_entries.div_ceil(self.entries_per_page),
                    egui::Button::new("›")
                        .min_size(egui::vec2(button_size, button_size)),
                );

                if next.clicked() {
                    self.active_page += 1;
                }

                // // Last page
                // if self.total_entries.div_ceil(self.entries_per_page) > 0 {
                //     self.page_button(
                //         ui, 
                //         self.total_entries.div_ceil(self.entries_per_page), 
                //         button_size
                //     );
                // }

                // Intermediate pages
                let pages = self.visible_pages();

                for page in pages.into_iter().rev() {
                    match page {
                        Some(page) => {
                            self.page_button(ui, page, button_size);
                        }
                        None => {
                            ui.label("...");
                        }
                    }
                }

                // Previous page
                let previous = ui.add_enabled(
                    self.active_page > 1,
                    egui::Button::new("‹")
                        .min_size(egui::vec2(button_size, button_size)),
                );

                if previous.clicked() {
                    self.active_page -= 1;
                }
            });
        });

        return Vec::new();
    }
}
