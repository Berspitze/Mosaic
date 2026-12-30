use egui::{FontId, Id, Sense, Vec2, pos2, vec2};

use crate::ui::theme::Theme;

pub struct EditableIconLabel<'a> {
    theme: &'a Theme,
    text: &'a mut String,
    icon: &'a egui::TextureHandle,
    size: Vec2,
    margin: egui::Margin,
    id: Id,
}

pub struct EditableIconLabelResponse {
    pub icon_response: egui::Response,
    pub text_response: egui::Response,
    pub submitted: bool,
    pub changed: bool,
}

impl<'a> EditableIconLabel<'a> {
    pub fn new(
        theme: &'a Theme,
        text: &'a mut String,
        icon: &'a egui::TextureHandle,
        size: Vec2,
        margin: egui::Margin,
        id: impl std::hash::Hash + std::fmt::Debug,
    ) -> Self {
        Self {
            theme,
            text,
            icon,
            size,
            margin,
            id: Id::unique(id),
        }
    }

    pub fn show(self, ui: &mut egui::Ui) -> EditableIconLabelResponse {
        let Self {
            theme,
            text,
            icon,
            size,
            margin,
            id,
        } = self;

        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

        let editing_id = id.with("editing");
        let original_id = id.with("original");

        let mut editing = ui.data_mut(|data| {
            data.get_temp::<bool>(editing_id).unwrap_or(false)
        });

        let colors = &theme.colors;
        let fg = colors.text;
        let tint = colors.selection;

        // Layout
        let width = rect.width();
        let pad = margin.leftf();
        let gap = (width * 0.03).clamp(6.0, 12.0);
        let icon_size = (width * 0.07).clamp(16.0, 22.0).round();
        let font_size = (width * 0.05).clamp(13.0, 15.0);

        // Icon region
        let icon_rect = egui::Rect::from_min_size(
            pos2(
                rect.left() + pad,
                rect.center().y - icon_size / 2.0,
            ),
            vec2(icon_size, icon_size),
        );

        let icon_response = ui.interact(
            icon_rect,
            id.with("icon"),
            Sense::click(),
        );

        egui::Image::new(icon)
            .fit_to_exact_size(icon_rect.size())
            .tint(tint)
            .paint_at(ui, icon_rect);

        // Text region
        let text_left = icon_rect.right() + gap;

        let text_rect = egui::Rect::from_min_max(
            pos2(
                text_left,
                rect.top() + margin.topf(),
            ),
            pos2(
                (rect.right() - margin.rightf()).max(text_left),
                (rect.bottom() - margin.bottomf()).max(rect.top()),
            ),
        );

        let text_response = ui.interact(
            text_rect,
            id.with("text"),
            Sense::click(),
        );

        let mut submitted = false;
        let mut changed = false;

        // Enter editing mode
        if text_response.clicked() && !editing {
            ui.data_mut(|data| {
                data.insert_temp(original_id, text.clone());
                data.insert_temp(editing_id, true);
            });

            editing = true;
        }

        if editing {
            // Editing appearance
            let frame = egui::Frame::new()
                .fill(colors.surface)
                .stroke(ui.visuals().widgets.active.bg_stroke)
                .corner_radius(5.0)
                .inner_margin(egui::Margin::symmetric(5, 2));

            let mut cancel = false;

            frame.show(ui, |ui| {
                let edit_rect = text_rect.shrink(1.0);

                let response = ui.put(
                    edit_rect,
                    egui::TextEdit::singleline(text)
                        .font(FontId::proportional(font_size))
                        .desired_width(edit_rect.width())
                        .frame(egui::Frame::NONE),
                );

                if response.gained_focus() {
                    response.request_focus();
                }

                if response.has_focus() {
                    if ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                        submitted = true;
                    }

                    if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                        cancel = true;
                    }
                }
            });

            // Commit
            if submitted {
                let original = ui.data_mut(|data| {
                    data.remove_temp::<String>(original_id)
                });

                changed = original.as_ref() != Some(text);

                ui.data_mut(|data| {
                    data.insert_temp(editing_id, false);
                });
            }

            // Cancel
            if cancel {
                if let Some(original) = ui.data_mut(|data| {
                    data.remove_temp::<String>(original_id)
                }) {
                    *text = original;
                }

                ui.data_mut(|data| {
                    data.insert_temp(editing_id, false);
                });
            }
        } else {
            // Normal label
            let mut job = egui::text::LayoutJob::simple_singleline(
                text.clone(),
                FontId::proportional(font_size),
                fg,
            );

            job.wrap = egui::text::TextWrapping::truncate_at_width(
                text_rect.width().max(0.0),
            );

            let galley = ui.painter().layout_job(job);

            let text_pos = pos2(
                text_rect.left(),
                text_rect.center().y - galley.size().y / 2.0,
            );

            ui.painter().galley(text_pos, galley, fg);
        }

        EditableIconLabelResponse {
            icon_response,
            text_response,
            submitted,
            changed,
        }
    }
}
