use egui::{FontId, Sense, Vec2, Widget, pos2, vec2};

use crate::ui::theme::Theme;

pub struct HyperlinkIconLabel<'a> {
    theme: &'a Theme,
    text: String,
    url: String,
    icon: &'a egui::TextureHandle,
    size: Vec2,
    margin: egui::Margin,
    active: bool,
}

impl<'a> HyperlinkIconLabel<'a> {
    pub fn new(
        theme: &'a Theme,
        text: impl Into<String>,
        url: impl Into<String>,
        icon: &'a egui::TextureHandle,
        size: Vec2,
        margin: egui::Margin,
        active: bool,
    ) -> Self {
        Self {
            theme,
            text: text.into(),
            url: url.into(),
            icon,
            size,
            margin,
            active,
        }
    }
}

impl Widget for HyperlinkIconLabel<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());

        if !ui.is_rect_visible(rect) {
            return response;
        }

        // Open URL on click
        if response.clicked() {
            ui.ctx().open_url(egui::OpenUrl {
                url: self.url,
                new_tab: true,
            });
        }

        // Colors
        let colors = &self.theme.colors;

        let fill = if self.active {
            colors.surface_raised
        } else if response.hovered() {
            colors.surface
        } else {
            colors.background
        };

        let fg = if response.hovered() {
            colors.selection
        } else if self.active {
            colors.text_secondary
        } else {
            colors.text
        };

        let tint = colors.selection;

        // Cursor
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        // Dynamic layout
        let margin = self.margin;
        let content_left = rect.left() + margin.leftf();
        let content_right = rect.right() - margin.rightf();
        let content_top = rect.top() + margin.topf();
        let content_bottom = rect.bottom() - margin.bottomf();

        let content_height = content_bottom - content_top;
        let content_width = content_right - content_left;

        let gap = (content_width * 0.03).clamp(6.0, 12.0);
        let icon_size = (content_height * 0.85).round();
        let font_size = (content_width * 0.05).clamp(13.0, 15.0);

        // Background
        ui.painter().rect_filled(rect, 7.0, fill);

        // Icon
        let icon_rect = egui::Rect::from_min_size(
            pos2(
                content_left,
                content_top + (content_height - icon_size) / 2.0,
            ),
            vec2(icon_size, icon_size),
        );

        egui::Image::new(self.icon)
            .fit_to_exact_size(vec2(icon_size, icon_size))
            .tint(tint)
            .paint_at(ui, icon_rect);

        // Label
        let text_left = icon_rect.right() + gap;

        let mut job = egui::text::LayoutJob::simple_singleline(
            self.text,
            FontId::proportional(font_size),
            fg,
        );

        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (content_right - text_left).max(0.0),
        );

        let galley = ui.painter().layout_job(job);

        let text_pos = pos2(
            text_left,
            content_top + (content_height - galley.size().y) / 2.0,
        );

        ui.painter().galley(text_pos, galley, fg);

        response
    }
}
