use std::sync::Arc;

use eframe::egui::{
    self, pos2, vec2, Align, Color32, CornerRadius, CursorIcon, FontId, Key, Layout, Painter,
    Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui,
};
use egui::{Frame, Margin, Shadow};

use crate::ui::{panels::Screen, theme};

// Shared metrics so every control in the header lines up.
const CONTROL_H: f32 = 40.0;
const RADIUS: u8 = 10;
const INSET: f32 = 4.0;
const INNER_RADIUS: u8 = RADIUS - INSET as u8;
const FONT_SIZE: f32 = 15.0;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaFilter {
    ALL,
    IMAGES,
    VIDEOS,
    ALBUMS,
}

impl MediaFilter {
    const ALL_FILTERS: [Self; 4] = [Self::ALL, Self::IMAGES, Self::VIDEOS, Self::ALBUMS];

    fn label(self) -> &'static str {
        match self {
            Self::ALL => "All",
            Self::IMAGES => "Images",
            Self::VIDEOS => "Videos",
            Self::ALBUMS => "Albums",
        }
    }
}

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaSort {
    NEWEST,
    OLDEST,
    NAME,
    SIZE,
}

impl MediaSort {
    const ALL: [Self; 4] = [Self::NEWEST, Self::OLDEST, Self::NAME, Self::SIZE];

    fn label(self) -> &'static str {
        match self {
            Self::NEWEST => "Newest",
            Self::OLDEST => "Oldest",
            Self::NAME => "Name",
            Self::SIZE => "Size",
        }
    }
}

pub struct Header {
    pub query: String,
    pub tags: Vec<String>,
    pub filter: usize,
    pub sort: MediaSort,
    sort_open: bool,

    theme: Arc<theme::Theme>,
}

impl Header {
    pub fn new(theme: Arc<theme::Theme>) -> Self {
        Self {
            query: String::new(),
            tags: Vec::new(),
            filter: 0,
            sort: MediaSort::NEWEST,
            sort_open: false,
            theme,
        }
    }

    /// One border rule for every control: subtle at rest, stronger on hover, accent when active.
    fn control_stroke(&self, hovered: bool, active: bool) -> Stroke {
        let t = &self.theme;
        let color = if active {
            t.accent
        } else if hovered {
            t.border
        } else {
            t.border_subtle
        };
        Stroke::new(1.0, color)
    }

    fn paint_control_bg(&self, painter: &Painter, rect: Rect, hovered: bool, active: bool) {
        let fill = if hovered && !active { self.theme.surface_hover } else { self.theme.surface };
        painter.rect(
            rect,
            CornerRadius::same(RADIUS),
            fill,
            self.control_stroke(hovered, active),
            StrokeKind::Inside,
        );
    }

    // ───────────────────────────── search bar ─────────────────────────────

    fn search_bar(&mut self, ui: &mut Ui) -> bool {
        let t = self.theme.clone();

        // Only take one row of height, not the whole panel.
        let (rect, bg_resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_H), Sense::click());
        let text_id = bg_resp.id.with("text");

        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(text_id));

        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }

        let painter = ui.painter().clone();
        if focused {
            // soft accent glow when focused
            let glow = Shadow {
                offset: [0, 0],
                blur: 8,
                spread: 0,
                color: t.accent.gamma_multiply(0.25),
            };
            painter.add(glow.as_shape(rect, CornerRadius::same(RADIUS)));
        }
        // the search field never takes the hover fill, it only reacts with its border
        painter.rect(
            rect,
            CornerRadius::same(RADIUS),
            t.surface,
            self.control_stroke(hovered, focused),
            StrokeKind::Inside,
        );

        // magnifying glass
        let icon_size = 18.0;
        let icon_center = pos2(rect.left() + 12.0 + icon_size / 2.0, rect.center().y);
        let icon_color = if focused { t.text_secondary } else { t.text_muted };
        Header::paint_magnifier(&painter, icon_center, icon_size, icon_color);

        // clear button (clears text and tags)
        let mut right_pad = 12.0;
        if !self.query.is_empty() || !self.tags.is_empty() {
            let x_center = pos2(rect.right() - 20.0, rect.center().y);
            let x_rect = Rect::from_center_size(x_center, vec2(24.0, 24.0));
            let x_resp = ui
                .interact(x_rect, bg_resp.id.with("clear"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if x_resp.hovered() {
                painter.circle_filled(x_center, 11.0, t.surface_hover);
            }
            let c = if x_resp.hovered() { t.text } else { t.text_muted };
            Header::paint_x(&painter, x_center, 4.5, Stroke::new(1.6, c));
            if x_resp.clicked() {
                self.query.clear();
                self.tags.clear();
                ui.memory_mut(|m| m.request_focus(text_id));
            }
            right_pad = 36.0;
        }

        // tag chips
        let font = FontId::proportional(14.0);
        let chip_h = CONTROL_H - INSET * 2.0 - 2.0;
        let chip_radius = CornerRadius::same(INNER_RADIUS);
        let mut x = icon_center.x + icon_size / 2.0 + 10.0;
        let mut remove: Option<usize> = None;

        for (i, tag) in self.tags.iter().enumerate() {
            let galley = painter.layout_no_wrap(tag.clone(), font.clone(), t.text);
            let pad = 10.0;
            let x_size = 16.0;
            let w = pad + galley.size().x + 6.0 + x_size + 4.0;
            let chip = Rect::from_min_size(
                pos2(x, rect.center().y - chip_h / 2.0),
                vec2(w, chip_h),
            );

            // Keep at least ~60px for typing; hide chips that don't fit.
            if chip.right() > rect.right() - right_pad - 60.0 {
                break;
            }

            painter.rect(
                chip,
                chip_radius,
                t.accent_soft,
                Stroke::new(1.0, t.accent.gamma_multiply(0.5)),
                StrokeKind::Inside,
            );
            painter.galley(
                pos2(chip.left() + pad, chip.center().y - galley.size().y / 2.0),
                galley,
                t.text,
            );

            // chip's own × button
            let xc = pos2(chip.right() - 4.0 - x_size / 2.0, chip.center().y);
            let xr = Rect::from_center_size(xc, vec2(x_size, x_size));
            let xresp = ui
                .interact(xr, text_id.with(("chip", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if xresp.hovered() {
                painter.circle_filled(xc, x_size / 2.0, t.accent.gamma_multiply(0.35));
            }
            Header::paint_x(&painter, xc, 3.0, Stroke::new(1.4, t.text));
            if xresp.clicked() {
                remove = Some(i);
            }

            x = chip.right() + 6.0;
        }
        if let Some(i) = remove {
            self.tags.remove(i);
        }

        // Backspace on an empty field removes the last chip.
        if focused && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::Backspace)) {
            self.tags.pop();
        }

        // text field, starts after the chips
        let text_font = FontId::proportional(FONT_SIZE);
        let row_height = ui
            .painter()
            .layout_no_wrap("Ag".to_owned(), text_font.clone(), t.text)
            .size()
            .y;
        let right = rect.right() - right_pad;
        let text_rect = Rect::from_min_max(
            pos2(x, rect.center().y - row_height / 2.0),
            pos2(right.max(x + 10.0), rect.center().y + row_height / 2.0),
        );
        let hint = if self.tags.is_empty() { "Search..." } else { "" };
        let resp = ui.put(
            text_rect,
            TextEdit::singleline(&mut self.query)
                .id(text_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(text_font)
                .text_color(t.text)
                .hint_text(RichText::new(hint).color(t.text_muted))
                .desired_width(text_rect.width()),
        );

        // Turn every finished tag="..." into a chip.
        if resp.changed() && Header::extract_tags(&mut self.query, &mut self.tags) {
            ui.ctx().request_repaint();
        }

        if bg_resp.clicked() {
            resp.request_focus();
        }

        resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
    }

    // ──────────────────────────── filter tabs ─────────────────────────────

    fn filter_tabs(&mut self, ui: &mut Ui) {
        let t = self.theme.clone();
        let font = FontId::proportional(FONT_SIZE);
        let seg_pad = 16.0;

        let painter = ui.painter().clone();
        let galleys: Vec<_> = MediaFilter::ALL_FILTERS
            .iter()
            .map(|f| painter.layout_no_wrap(f.label().to_owned(), font.clone(), t.text))
            .collect();
        let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + seg_pad * 2.0).collect();
        let total_w = widths.iter().sum::<f32>() + INSET * 2.0;

        let (rect, outer) = ui.allocate_exact_size(vec2(total_w, CONTROL_H), Sense::hover());
        self.paint_control_bg(&painter, rect, false, false);

        // segment rects
        let inner_h = CONTROL_H - INSET * 2.0;
        let mut x = rect.left() + INSET;
        let segs: Vec<Rect> = widths
            .iter()
            .map(|w| {
                let r = Rect::from_min_size(pos2(x, rect.top() + INSET), vec2(*w, inner_h));
                x += w;
                r
            })
            .collect();

        // sliding selection pill
        self.filter = self.filter.min(segs.len() - 1);
        let target = segs[self.filter];
        let anim_id = outer.id.with("indicator");
        let ctx = ui.ctx();
        let l = ctx.animate_value_with_time(anim_id.with("l"), target.left(), 0.15);
        let r = ctx.animate_value_with_time(anim_id.with("r"), target.right(), 0.15);
        let indicator = Rect::from_min_max(pos2(l, target.top()), pos2(r, target.bottom()));
        painter.rect(
            indicator,
            CornerRadius::same(INNER_RADIUS),
            t.surface_active,
            Stroke::new(1.0, t.border),
            StrokeKind::Inside,
        );

        for (i, (seg, galley)) in segs.iter().zip(galleys).enumerate() {
            let resp = ui
                .interact(*seg, outer.id.with(("seg", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() {
                self.filter = i;
            }

            let selected = self.filter == i;
            let color = if selected {
                t.text
            } else if resp.hovered() {
                t.text_secondary
            } else {
                t.text_muted
            };
            let pos = seg.center() - galley.size() / 2.0;
            painter.galley_with_override_text_color(pos, galley, color);
        }
    }

    // ─────────────────────────── sort dropdown ────────────────────────────

    fn sort_dropdown(&mut self, ui: &mut Ui) {
        let t = self.theme.clone();
        let font = FontId::proportional(FONT_SIZE);
        let painter = ui.painter().clone();

        let prefix = painter.layout_no_wrap("Sort by".to_owned(), font.clone(), t.text_muted);
        let value = painter.layout_no_wrap(self.sort.label().to_owned(), font.clone(), t.text);
        let (pw, vw, th) = (prefix.size().x, value.size().x, prefix.size().y);

        let pad = 14.0;
        let chevron_w = 10.0;
        let size = vec2(pad + pw + 6.0 + vw + 10.0 + chevron_w + pad, CONTROL_H);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        self.paint_control_bg(&painter, rect, resp.hovered(), self.sort_open);

        let y = rect.center().y - th / 2.0;
        let mut x = rect.left() + pad;
        painter.galley(pos2(x, y), prefix, t.text_muted);
        x += pw + 6.0;
        painter.galley(pos2(x, y), value, t.text);
        x += vw + 10.0;

        let open_t = ui.ctx().animate_bool_with_time(resp.id.with("chev"), self.sort_open, 0.12);
        Header::paint_chevron(
            &painter,
            pos2(x + chevron_w / 2.0, rect.center().y),
            open_t,
            t.text_secondary,
        );

        if resp.clicked() {
            self.sort_open = !self.sort_open;
        }

        if !self.sort_open {
            return;
        }

        let area = egui::Area::new(resp.id.with("popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.left_bottom() + vec2(0.0, 6.0))
            .show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(t.panel)
                    .stroke(Stroke::new(1.0, t.border))
                    .corner_radius(CornerRadius::same(RADIUS))
                    .inner_margin(Margin::same(INSET as i8))
                    .shadow(Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(90),
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let w = rect.width() - INSET * 2.0;
                        for s in MediaSort::ALL {
                            let (row, item) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                            let item = item.on_hover_cursor(CursorIcon::PointingHand);
                            let selected = self.sort == s;

                            if item.hovered() {
                                ui.painter().rect_filled(
                                    row,
                                    CornerRadius::same(INNER_RADIUS),
                                    t.surface_hover,
                                );
                            }
                            let color = if selected { t.text } else { t.text_secondary };
                            let g = ui.painter().layout_no_wrap(
                                s.label().to_owned(),
                                FontId::proportional(14.0),
                                color,
                            );
                            ui.painter().galley(
                                pos2(row.left() + 10.0, row.center().y - g.size().y / 2.0),
                                g,
                                color,
                            );
                            if selected {
                                Header::paint_check(
                                    ui.painter(),
                                    pos2(row.right() - 14.0, row.center().y),
                                    t.accent,
                                );
                            }

                            if item.clicked() {
                                self.sort = s;
                                self.sort_open = false;
                            }
                        }
                    });
            });

        let clicked_outside = ui.input(|i| i.pointer.any_click())
            && !area.response.contains_pointer()
            && !resp.clicked();
        if clicked_outside || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.sort_open = false;
        }
    }

    // ───────────────────────────── painters ───────────────────────────────

    fn paint_magnifier(painter: &Painter, center: Pos2, size: f32, color: Color32) {
        let r = size * 0.30;
        let c = center + vec2(-size * 0.08, -size * 0.08);
        painter.circle_stroke(c, r, Stroke::new(2.0, color));
        let dir = vec2(1.0, 1.0).normalized();
        painter.line_segment([c + dir * r, c + dir * (r + size * 0.30)], Stroke::new(2.2, color));
    }

    fn paint_x(painter: &Painter, c: Pos2, s: f32, stroke: Stroke) {
        painter.line_segment([c + vec2(-s, -s), c + vec2(s, s)], stroke);
        painter.line_segment([c + vec2(-s, s), c + vec2(s, -s)], stroke);
    }

    /// `open` goes 0.0 (pointing down) → 1.0 (pointing up).
    fn paint_chevron(painter: &Painter, c: Pos2, open: f32, color: Color32) {
        let w = 4.5;
        let h = 2.5 * (1.0 - 2.0 * open);
        let stroke = Stroke::new(1.8, color);
        painter.line_segment([c + vec2(-w, -h), c + vec2(0.0, h)], stroke);
        painter.line_segment([c + vec2(0.0, h), c + vec2(w, -h)], stroke);
    }

    fn paint_check(painter: &Painter, c: Pos2, color: Color32) {
        let stroke = Stroke::new(1.8, color);
        painter.line_segment([c + vec2(-4.5, 0.0), c + vec2(-1.5, 3.0)], stroke);
        painter.line_segment([c + vec2(-1.5, 3.0), c + vec2(4.5, -3.5)], stroke);
    }

    fn extract_tags(query: &mut String, tags: &mut Vec<String>) -> bool {
        let mut found = false;
        while let Some(start) = query.find("tag=\"") {
            let value_start = start + 5;
            let Some(len) = query[value_start..].find('"') else { break }; // wait for the closing quote
            let value = query[value_start..value_start + len].trim().to_string();
            query.replace_range(start..value_start + len + 1, "");
            if !value.is_empty() && !tags.contains(&value) {
                tags.push(value);
            }
            found = true;
        }
        if found {
            *query = query.trim_start().to_string();
        }
        found
    }
}

impl Screen for Header {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
            self.search_bar(ui);
            ui.horizontal(|ui| {
                self.filter_tabs(ui);
                // push the dropdown to the right edge, same row height
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), CONTROL_H),
                    Layout::right_to_left(Align::Center),
                    |ui| self.sort_dropdown(ui),
                );
            });
        });

        Vec::new()
    }
}
