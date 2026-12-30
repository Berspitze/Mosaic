use egui::{FontId, Sense, Vec2, Widget, pos2, vec2};

use crate::ui::{Widget::BOX_PAD_X, theme::Theme};

pub struct IconLabel<'a> {
    theme: &'a Theme,
    text: String,
    icon: &'a egui::TextureHandle,
    size: Vec2,
    margin: egui::Margin,
    active: Option<bool>,
}

impl<'a> IconLabel<'a> {
    /// active None means that it doesnt support active element
    pub fn new(
        theme: &'a Theme,
        text: impl Into<String>,
        icon: &'a egui::TextureHandle,
        size: Vec2,
        margin: egui::Margin,
        active: Option<bool>,
    ) -> Self {
        Self {
            theme,
            text: text.into(),
            icon,
            size,
            margin,
            active,
        }
    }
}

impl<'a> Widget for IconLabel<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());

        if !ui.is_rect_visible(rect) {
            return response;
        }

        // Colors
        let colors = &self.theme.colors;

        let fill = match self.active {
            Some(active) => {
                if active {
                    colors.surface_raised
                } else if response.hovered() {
                    colors.surface
                } else {
                    colors.background
                }
            },
            None => {
                colors.background
            }
        };

        let fg = if self.active.is_some_and(|active| active) {
            colors.text_secondary
        } else {
            colors.text
        };

        // Background
        ui.painter().rect_filled(rect, 7.0, fill);

        // Content area
        let content = egui::Rect::from_min_max(
            pos2(
                rect.left() + self.margin.leftf(),
                rect.top() + self.margin.topf(),
            ),
            pos2(
                rect.right() - self.margin.rightf(),
                rect.bottom() - self.margin.bottomf(),
            ),
        );

        if content.width() <= 0.0 || content.height() <= 0.0 {
            return response;
        }

        // Layout: match nav_label
        let width = rect.width();
        let pad = self.margin.leftf();
        let gap = (width * 0.03).clamp(6.0, 12.0);
        let icon_size = (width * 0.07).clamp(16.0, 22.0).round();
        let font_size = (width * 0.05).clamp(13.0, 15.0);

        // Icon
        let icon_rect = egui::Rect::from_min_size(
            pos2(
                rect.left() + pad,
                rect.center().y - icon_size / 2.0,
            ),
            vec2(icon_size, icon_size),
        );

        egui::Image::new(self.icon)
            .fit_to_exact_size(icon_rect.size())
            .tint(colors.selection)
            .paint_at(ui, icon_rect);

        // Text
        let text_left = (icon_rect.right() + gap + BOX_PAD_X).round();
        let available_width = (rect.right() - pad - BOX_PAD_X - text_left).max(0.0);

        let mut job = egui::text::LayoutJob::simple_singleline(
            self.text,
            FontId::proportional(font_size),
            fg,
        );

        job.wrap = egui::text::TextWrapping::truncate_at_width(available_width);

        let galley = ui.painter().layout_job(job);

        let text_pos = pos2(
            text_left,
            rect.center().y - galley.size().y / 2.0,
        );

        ui.painter().galley(text_pos, galley, fg);

        return response;
    }
}
