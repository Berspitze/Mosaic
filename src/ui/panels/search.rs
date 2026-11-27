use eframe::egui::{
    self, pos2, vec2, Align, Color32, CornerRadius, CursorIcon, FontId, Id, Key,
    KeyboardShortcut, Layout, Modifiers, Painter, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
};
use egui::{Frame, HoveredFile, Margin, Shadow, Vec2};

use crate::ui::panels::{Screen, widgets::{self, Icon, SURFACE}};
use super::tag::Tag;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaFilter {
    ALL,
    IMAGES,
    VIDEOS,
    ALBUMS,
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
    pub filter: MediaFilter,
    pub sort: MediaSort,
    sort_open: bool,
}

impl Header {
    pub fn new() -> Self {
        return Self {
            query: String::new(),
            tags: Vec::new(),
            filter: MediaFilter::ALL,
            sort: MediaSort::NEWEST,
            sort_open: false,
        };
    }

    fn search_bar(&mut self, ui: &mut Ui) -> bool {
        let size = ui.available_size();
        let height = size.y;
        let radius = CornerRadius::same((height / 2.0).min(255.0) as u8);
        let (rect, bg_resp) = ui.allocate_exact_size(size, Sense::click());
        let text_id = bg_resp.id.with("text");

        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(text_id));
        let visuals = ui.visuals().clone();

        // Set the text cursor first so the chip/clear buttons can override it with a hand.
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }

        let painter = ui.painter();
        if hovered || focused {
            let shadow = Shadow {
                offset: [0, 2],
                blur: 10,
                spread: 0,
                color: Color32::from_black_alpha(if visuals.dark_mode { 90 } else { 45 }),
            };
            painter.add(shadow.as_shape(rect, radius));
        }
        painter.rect(rect, radius, visuals.extreme_bg_color, Stroke::NONE, StrokeKind::Inside);

        // --- magnifying glass ---
        let icon_size = 18.0;
        let icon_center = Pos2::new(rect.left() + 16.0 + icon_size / 2.0, rect.center().y);
        let icon_color = visuals.strong_text_color();
        self.paint_magnifier(painter, icon_center, icon_size, icon_color);

        // --- clear button (clears text and tags) ---
        let mut right_pad = 16.0;
        if !self.query.is_empty() || !self.tags.is_empty() {
            let x_center = Pos2::new(rect.right() - 22.0, rect.center().y);
            let x_rect = Rect::from_center_size(x_center, vec2(24.0, 24.0));
            let x_resp = ui
                .interact(x_rect, bg_resp.id.with("clear"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let c = if x_resp.hovered() { visuals.strong_text_color() } else { icon_color };
            let s = 5.0;
            let stroke = Stroke::new(1.8, c);
            ui.painter().line_segment([x_center + vec2(-s, -s), x_center + vec2(s, s)], stroke);
            ui.painter().line_segment([x_center + vec2(-s, s), x_center + vec2(s, -s)], stroke);
            if x_resp.clicked() {
                self.query.clear();
                self.tags.clear();
                ui.memory_mut(|m| m.request_focus(text_id));
            }
            right_pad = 40.0;
        }

        // --- tag chips ---
        let row_height = ui.text_style_height(&egui::TextStyle::Body);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let chip_v_margin = 3.0;
        let chip_h = rect.height() - chip_v_margin * 2.0;
        let chip_radius = CornerRadius::same((chip_h / 2.0) as u8);
        let mut x = icon_center.x + icon_size / 2.0 + 10.0;
        let mut remove: Option<usize> = None;

        for (i, tag) in self.tags.iter().enumerate() {
            let galley = ui.painter().layout_no_wrap(tag.clone(), font.clone(), visuals.text_color());
            let pad = 10.0;
            let x_size = 14.0;
            let w = pad + galley.size().x + 6.0 + x_size + 6.0;
            let chip = Rect::from_min_size(Pos2::new(x, rect.center().y - chip_h / 2.0), vec2(w, chip_h));

            // Keep at least ~60px for typing; hide chips that don't fit.
            if chip.right() > rect.right() - right_pad - 60.0 {
                break;
            }

            ui.painter().rect_filled(chip, chip_radius, visuals.widgets.inactive.bg_fill);
            ui.painter().galley(
                Pos2::new(chip.left() + pad, chip.center().y - galley.size().y / 2.0),
                galley,
                visuals.text_color(),
            );

            // chip's own × button
            let xc = Pos2::new(chip.right() - 6.0 - x_size / 2.0, chip.center().y);
            let xr = Rect::from_center_size(xc, vec2(x_size, x_size));
            let xresp = ui
                .interact(xr, text_id.with(("chip", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if xresp.hovered() {
                ui.painter().circle_filled(xc, x_size / 2.0, visuals.widgets.hovered.bg_fill);
            }
            let s = 3.5;
            let st = Stroke::new(1.5, visuals.text_color());
            ui.painter().line_segment([xc + vec2(-s, -s), xc + vec2(s, s)], st);
            ui.painter().line_segment([xc + vec2(-s, s), xc + vec2(s, -s)], st);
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

        // --- text field, starts after the chips ---
        let right = rect.right() - right_pad;
        let text_rect = Rect::from_min_max(
            Pos2::new(x, rect.center().y - row_height / 2.0),
            Pos2::new(right.max(x + 10.0), rect.center().y + row_height / 2.0),
        );
        let resp = ui.put(
            text_rect,
            TextEdit::singleline(&mut self.query)
                .id(text_id)
                .frame(Frame::NONE)
                .margin(egui::Margin::ZERO)
                .hint_text(if self.tags.is_empty() { "Search..." } else { "" })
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
 
    fn sort_dropdown(&mut self, ui: &mut Ui) {
        let font = FontId::proportional(15.0);
        let p = ui.painter().clone();
        let prefix = p.layout_no_wrap("Sort by:".to_owned(), font.clone(), widgets::MUTED);
        let value = p.layout_no_wrap(self.sort.label().to_owned(), font, widgets::TEXT);
        let (pw, vw, th) = (prefix.size().x, value.size().x, prefix.size().y);
 
        let pad = 10.0;
        let size = vec2(pad + pw + 6.0 + vw + 8.0 + 12.0 + pad, 40.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
 
        if resp.hovered() || self.sort_open {
            p.rect_filled(rect, CornerRadius::same(8), widgets::CHIP_BG);
        }
        let y = rect.center().y - th / 2.0;
        let mut x = rect.left() + pad;
        p.galley(pos2(x, y), prefix, widgets::MUTED);
        x += pw + 6.0;
        p.galley(pos2(x, y), value, widgets::TEXT);
        x += vw + 8.0;
        widgets::paint_chevron(&p, pos2(x + 6.0, rect.center().y), widgets::TEXT);
 
        if resp.clicked() {
            self.sort_open = !self.sort_open;
        }
 
        if self.sort_open {
            let area = egui::Area::new(Id::unique("test"))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.left_bottom() + vec2(0.0, 6.0))
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(widgets::SURFACE)
                        .stroke(Stroke::new(1.0, widgets::DIVIDER))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_min_width(rect.width());
                            for s in MediaSort::ALL {
                                let item = ui.selectable_value(
                                    &mut self.sort,
                                    s,
                                    RichText::new(s.label()).color(widgets::TEXT).size(14.0),
                                );
                                if item.clicked() {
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
    }

    fn paint_magnifier(
        &mut self,
        painter: &egui::Painter, 
        center: Pos2, 
        size: f32, 
        color: Color32
    ) {
        let r = size * 0.30;
        let c = center + vec2(-size * 0.08, -size * 0.08);
        painter.circle_stroke(c, r, Stroke::new(2.0, color));
        let dir = vec2(1.0, 1.0).normalized();
        painter.line_segment(
            [c + dir * r, c + dir * (r + size * 0.30)],
            Stroke::new(2.4, color),
        );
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
        return found;
    }
}

impl Screen for Header {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        self.search_bar(ui);



        return Vec::new();
    }
}



