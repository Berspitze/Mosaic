use std::sync::Arc;

use egui::{
    FontId, Response, Sense, Ui, Vec2, pos2, vec2,
};

use crate::ui::{Widget::{BOX_PAD_X, BOX_PAD_Y}, theme::Theme};

pub struct EditableIconLabel {
    theme: Arc<Theme>,
    value: String,
    edit_value: String,
    icon: egui::TextureHandle,
    margin: egui::Margin,
    active: bool,
    editing: bool,
    placeholder: String,
    focus_pending: bool,
}

impl EditableIconLabel {
    pub fn new(
        theme: Arc<Theme>,
        value: impl Into<String>,
        icon: egui::TextureHandle,
        margin: egui::Margin,
        active: bool,
    ) -> Self {
        let value = value.into();

        Self {
            theme,
            edit_value: value.clone(),
            value,
            icon,
            margin,
            active,
            editing: false,
            placeholder: "Enter a value...".to_string(),
            focus_pending: false,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn ui(&mut self, ui: &mut Ui, size: Vec2) -> Response {
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());

        if !ui.is_rect_visible(rect) {
            return response;
        }

        let colors = &self.theme.colors;

        // colors
        let fill = if self.active {
            colors.surface_raised
        } else if response.contains_pointer() || self.editing {
            colors.surface
        } else {
            colors.background
        };

        let fg = if self.active {
            colors.text_secondary
        } else {
            colors.text
        };

        ui.painter().rect_filled(rect, 7.0, fill);

        let content = egui::Rect::from_min_max(
            pos2(rect.left() + self.margin.leftf(), rect.top() + self.margin.topf()),
            pos2(rect.right() - self.margin.rightf(), rect.bottom() - self.margin.bottomf()),
        );

        if content.width() <= 0.0 || content.height() <= 0.0 {
            return response;
        }

        // Layout
        let width = rect.width();
        let gap = (width * 0.03).clamp(6.0, 12.0);
        let icon_size = (width * 0.07).clamp(16.0, 22.0).round();
        let font_id = FontId::proportional((width * 0.05).clamp(13.0, 15.0));

        let icon_rect = egui::Rect::from_min_size(
            pos2(content.left(), rect.center().y - icon_size / 2.0),
            vec2(icon_size, icon_size),
        );

        egui::Image::new(&self.icon)
            .fit_to_exact_size(icon_rect.size())
            .tint(colors.selection)
            .paint_at(ui, icon_rect);

        // Text position, with room for the box always reserved
        let text_left = (icon_rect.right() + gap + BOX_PAD_X).round();
        let text_width = (content.right() - BOX_PAD_X - text_left).max(0.0);

        let shown = if self.value.is_empty() {
            &self.placeholder
        } else {
            &self.value
        };

        let mut job = egui::text::LayoutJob::simple_singleline(
            shown.to_string(),
            font_id.clone(),
            fg,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(text_width);
        let galley = ui.painter().layout_job(job);

        let text_height = galley.size().y;
        let text_rect = egui::Rect::from_min_size(
            pos2(text_left, (rect.center().y - text_height / 2.0).round()),
            vec2(text_width, text_height),
        );
        let box_rect = text_rect.expand2(vec2(BOX_PAD_X, BOX_PAD_Y));
        let edit_id = response.id.with("edit");

        if self.editing {
            ui.painter().rect(
                box_rect,
                4.0,
                colors.background,
                egui::Stroke::new(1.0, colors.selection),
                egui::StrokeKind::Inside,
            );

            // makes widget edit inplace, doesnt affect parent
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
            child.spacing_mut().interact_size.y = text_height;
            let edit_response = child.add(
                egui::TextEdit::singleline(&mut self.edit_value)
                    .id(edit_id)
                    .font(font_id)
                    .text_color(fg)
                    .hint_text(self.placeholder.as_str())
                    .desired_width(text_width)
                    .align(egui::Align2::LEFT_CENTER)
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO),
            );

            if self.focus_pending {
                edit_response.request_focus();
                self.focus_pending = false;
            } else if edit_response.lost_focus() {
                // Escape cancels; Enter or clicking away saves
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.cancel();
                } else {
                    self.confirm();
                }
                ui.ctx().request_repaint();
            }

            response |= edit_response;
        } else {
            // Only the text itself starts editing, not the whole row
            let hit_rect = egui::Rect::from_min_size(text_rect.min, galley.size())
                .expand2(vec2(BOX_PAD_X, BOX_PAD_Y));

            let text_response = ui
                .interact(hit_rect, response.id.with("text"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::Text);

            ui.painter().galley(text_rect.min, galley, fg);

            if text_response.clicked() {
                self.edit_value = self.value.clone();
                self.editing = true;
                self.focus_pending = true;
                ui.ctx().request_repaint();
            }
        }

        return response;
    }

    fn confirm(&mut self) {
        self.value = self.edit_value.clone();
        self.editing = false;
    }

    fn cancel(&mut self) {
        self.edit_value = self.value.clone();
        self.editing = false;
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}
