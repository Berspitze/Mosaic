use egui::{FontId, Sense, Vec2, Widget, pos2};

use crate::ui::theme::Theme;

pub struct InfoLabel<'a> {
    theme: &'a Theme,
    label: String,
    info: String,
    size: Vec2,
    margin: egui::Margin,
}

impl <'a> InfoLabel<'a> {
    pub fn new(
        theme: &'a Theme,
        label: impl Into<String>, 
        info: impl Into<String>, 
        size: Vec2,
        margin: egui::Margin,
    ) -> Self {
        return Self {
            theme,
            label: label.into(),
            info: info.into(),
            size,
            margin,
        };
    }
}

impl <'a> Widget for InfoLabel<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());

        if !ui.is_rect_visible(rect) {
            return response;
        }

        // colors
        let colors = &self.theme.colors;
        let fill = colors.background;
        let info_color = colors.text_muted;
        let label_color = colors.text;

        // dyn layout
        let margin = self.margin;
        let content_left = rect.left() + margin.leftf();
        let content_right = rect.right() - margin.rightf();
        let content_top = rect.top() + margin.topf();
        let content_bottom = rect.bottom() - margin.bottomf();

        let content_height = content_bottom - content_top;
        let content_width = content_right - content_left;

        let gap = (content_width * 0.03).clamp(6.0, 12.0);
        let font_size = (content_width * 0.05).clamp(13.0, 15.0);

        // background
        ui.painter().rect_filled(rect, 7.0, fill);

        // label
        let text_left = content_left;

        let mut job = egui::text::LayoutJob::simple_singleline(
            self.label,
            FontId::proportional(font_size),
            label_color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (content_right - text_left).max(0.0),
        );

        let label_galley = ui.painter().layout_job(job);
        let label_text_pos = pos2(
            text_left,
            content_top + (content_height - label_galley.size().y) / 2.0,
        );
        ui.painter().galley(label_text_pos, label_galley.clone(), label_color);

        // info
        let text_left = label_text_pos.x + label_galley.size().x + gap;

        let mut job = egui::text::LayoutJob::simple_singleline(
            self.info,
            FontId::proportional(font_size),
            info_color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (content_right - text_left).max(0.0),
        );

        let info_galley = ui.painter().layout_job(job);
        let info_text_pos = pos2(
            text_left,
            content_top + (content_height - info_galley.size().y) / 2.0,
        );
        ui.painter().galley(info_text_pos, label_galley, label_color);
        
        return response;
    }
}
