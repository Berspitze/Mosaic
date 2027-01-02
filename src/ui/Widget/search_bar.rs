use std::sync::Arc;

use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, Frame, Margin, Painter, Pos2,
    Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::ui::theme::Theme;

pub struct SearchBar {
    theme: Arc<Theme>,
    query: String,
}

impl SearchBar {
    pub fn new(theme: Arc<Theme>) -> Self {
        Self {
            theme,
            query: String::new(),
        }
    }

    /// The current search text, trimmed.
    pub fn query(&self) -> &str {
        self.query.trim()
    }

    /// Draws the bar at exactly `size`. Icon, text and padding scale with the height.
    /// The returned response reports `changed()` on typing and on clear.
    pub fn ui(&mut self, ui: &mut Ui, size: Vec2) -> Response {
        let colors = &self.theme.colors;
        let size = size.max(Vec2::ZERO);

        // 1.0 at 40 tall; limited so the contents stay legible and in proportion
        let k = (size.y / 40.0).clamp(0.7, 1.5);
        let corner = CornerRadius::same((10.0 * k).round() as u8);

        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let text_id = response.id.with("text");

        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(text_id));
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }

        // background, with a soft accent glow when focused
        let glow_painter = ui
            .painter()
            .with_clip_rect(rect.expand(10.0).intersect(ui.clip_rect()));
        if focused {
            let glow = Shadow {
                offset: [0, 0],
                blur: 8,
                spread: 0,
                color: colors.accent.gamma_multiply(0.25),
            };
            glow_painter.add(glow.as_shape(rect, corner));
        }
        let border = if focused {
            colors.accent
        } else if hovered {
            colors.border
        } else {
            colors.border_subtle
        };
        glow_painter.rect(
            rect,
            corner,
            colors.surface,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));

        // magnifier
        let icon = 18.0 * k;
        let icon_center = pos2(rect.left() + 12.0 * k + icon / 2.0, rect.center().y);
        let icon_color = if focused {
            colors.text_secondary
        } else {
            colors.text_muted
        };
        paint_magnifier(&painter, icon_center, icon, icon_color);

        // clear button, only when there is text
        let mut cleared = false;
        let mut right_pad = 12.0 * k;
        if !self.query.is_empty() {
            right_pad = 36.0 * k;
            let center = pos2(rect.right() - 20.0 * k, rect.center().y);
            let clear = ui
                .interact(
                    Rect::from_center_size(center, Vec2::splat(24.0 * k)),
                    text_id.with("clear"),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);

            if clear.hovered() {
                painter.circle_filled(center, 11.0 * k, colors.surface_raised);
            }
            let color = if clear.hovered() {
                colors.text
            } else {
                colors.text_muted
            };
            paint_x(&painter, center, 4.5 * k, Stroke::new(1.6, color));

            if clear.clicked() {
                self.query.clear();
                cleared = true;
                ui.memory_mut(|m| m.request_focus(text_id));
            }
        }

        // text field
        let font = FontId::proportional(15.0 * k);
        let row_h = painter
            .layout_no_wrap("Ag".to_owned(), font.clone(), colors.text)
            .size()
            .y;
        let right = rect.right() - right_pad;
        let left = (rect.left() + 40.0 * k).min(right);
        let text_rect = Rect::from_min_max(
            pos2(left, rect.center().y - row_h / 2.0),
            pos2(right, rect.center().y + row_h / 2.0),
        );

        // `place`, not `put`: `put` would pull the layout cursor up and eat the gap below
        let mut edit = ui.place(
            text_rect,
            TextEdit::singleline(&mut self.query)
                .id(text_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(font)
                .text_color(colors.text)
                .hint_text(
                    RichText::new("Search...")
                        .size(15.0 * k)
                        .color(colors.text_muted),
                )
                .desired_width(text_rect.width()),
        );

        if response.clicked() {
            edit.request_focus();
        }
        if cleared {
            edit.mark_changed();
        }
        edit
    }
}

fn paint_magnifier(painter: &Painter, center: Pos2, icon: f32, color: Color32) {
    let r = icon * 0.30;
    let c = center - Vec2::splat(icon) * 0.08;
    let dir = vec2(1.0, 1.0).normalized();
    painter.circle_stroke(c, r, Stroke::new(2.0, color));
    painter.line_segment(
        [c + dir * r, c + dir * (r + icon * 0.30)],
        Stroke::new(2.2, color),
    );
}

fn paint_x(painter: &Painter, c: Pos2, s: f32, stroke: Stroke) {
    painter.line_segment([c + vec2(-s, -s), c + vec2(s, s)], stroke);
    painter.line_segment([c + vec2(-s, s), c + vec2(s, -s)], stroke);
}
