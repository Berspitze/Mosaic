use eframe::egui::{
    self, pos2, vec2, Align, Color32, CornerRadius, CursorIcon, FontId, Id, Key,
    KeyboardShortcut, Layout, Modifiers, Painter, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
};
use std::hash::{Hash, Hasher};

use crate::ui::{panels::tag::Tag, theme::Theme};

pub const BG: Color32 = Color32::from_rgb(22, 22, 28);
pub const SURFACE: Color32 = Color32::from_rgb(37, 37, 46);
pub const CHIP_BG: Color32 = Color32::from_rgb(36, 36, 44);
pub const CHIP_HOVER: Color32 = Color32::from_rgb(48, 48, 58);
pub const KBD_BG: Color32 = Color32::from_rgb(52, 52, 62);
pub const ACCENT: Color32 = Color32::from_rgb(108, 99, 255);
pub const TEXT: Color32 = Color32::from_rgb(222, 222, 230);
pub const MUTED: Color32 = Color32::from_rgb(140, 140, 152);
pub const DIVIDER: Color32 = Color32::from_rgb(58, 58, 68);

#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub enum Icon {
    IMAGE,
    PLAY,
    FOLDER,
}

pub fn chip(ui: &mut Ui, selected: bool, icon: Icon, label: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(15.0),
        Color32::PLACEHOLDER,
    );
    let (pad, icon_sz, gap) = (20.0, 18.0, 10.0);
    let text_size = galley.size();
    let size = vec2(pad * 2.0 + icon_sz + gap + text_size.x, 40.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
 
    if ui.is_rect_visible(rect) {
        let fill = if selected {
            ACCENT
        } else if resp.hovered() {
            CHIP_HOVER
        } else {
            CHIP_BG
        };
        let fg = if selected { Color32::WHITE } else { TEXT };
        let p = ui.painter();
 
        p.rect_filled(rect, CornerRadius::same(20), fill);
        let icon_rect = Rect::from_center_size(
            pos2(rect.left() + pad + icon_sz / 2.0, rect.center().y),
            vec2(icon_sz, icon_sz),
        );
        paint_icon(p, icon, icon_rect, fg);
        let text_pos = pos2(icon_rect.right() + gap, rect.center().y - text_size.y / 2.0);
        p.galley(text_pos, galley, fg);
    }
 
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
 
/// Draws a `key value ×` pill. Returns true when the × was clicked.
pub fn tag_chip(ui: &mut Ui, tag: &Tag) -> bool {
    let color = tag_color(&tag.key);
    let p = ui.painter().clone();
    let key = p.layout_no_wrap(tag.key.clone(), FontId::proportional(12.0), Color32::PLACEHOLDER);
    let val = p.layout_no_wrap(tag.value.clone(), FontId::proportional(14.0), Color32::PLACEHOLDER);
    let (kw, kh, vw, vh) = (key.size().x, key.size().y, val.size().x, val.size().y);
 
    let (pad, gap, x_sz) = (10.0, 6.0, 14.0);
    let size = vec2(pad + kw + gap + vw + gap + x_sz + pad * 0.7, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
 
    // Tinted fill with a solid outline in the tag's colour.
    let fill = color.gamma_multiply(if resp.hovered() { 0.35 } else { 0.25 });
    p.rect_filled(rect, CornerRadius::same(14), fill);
    p.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, color), StrokeKind::Inside);
 
    let mut x = rect.left() + pad;
    p.galley(pos2(x, rect.center().y - kh / 2.0), key, color);
    x += kw + gap;
    p.galley(pos2(x, rect.center().y - vh / 2.0), val, Color32::WHITE);
    x += vw + gap;
 
    let x_rect = Rect::from_center_size(pos2(x + x_sz / 2.0, rect.center().y), vec2(x_sz, x_sz));
    let over_x = resp.hover_pos().is_some_and(|pt| x_rect.expand(2.0).contains(pt));
    if over_x {
        p.circle_filled(x_rect.center(), x_sz / 2.0 + 1.0, color.gamma_multiply(0.5));
    }
    let s = Stroke::new(1.4, Color32::WHITE);
    let c = x_rect.center();
    p.line_segment([c + vec2(-3.0, -3.0), c + vec2(3.0, 3.0)], s);
    p.line_segment([c + vec2(3.0, -3.0), c + vec2(-3.0, 3.0)], s);
 
    if over_x {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked() && resp.interact_pointer_pos().is_some_and(|pt| x_rect.expand(2.0).contains(pt))
}
 
/// Stable colour per key; a few keys get hand-picked colours.
pub fn tag_color(key: &str) -> Color32 {
    match key {
        "tag" => return Color32::from_rgb(72, 199, 142),
        "type" => return Color32::from_rgb(108, 99, 255),
        "author" => return Color32::from_rgb(255, 159, 67),
        _ => {}
    }
    const PALETTE: [Color32; 6] = [
        Color32::from_rgb(72, 199, 142),
        Color32::from_rgb(255, 159, 67),
        Color32::from_rgb(84, 160, 255),
        Color32::from_rgb(255, 107, 129),
        Color32::from_rgb(196, 120, 255),
        Color32::from_rgb(255, 211, 42),
    ];
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    PALETTE[(h.finish() as usize) % PALETTE.len()]
}

pub fn move_cursor_to_end(ctx: &egui::Context, id: Id, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) {
        let end = CCursor::new(text.chars().count());
        state.cursor.set_char_range(Some(CCursorRange::one(end)));
        state.store(ctx, id);
    }
}
 
// ---------- Query parsing ----------
 
/// Pulls every *finished* `key="value"` or `key=value ` token out of `text`.
/// Quoted values commit once the closing quote is typed; unquoted values
/// commit when followed by a space. Unfinished tokens stay as plain text.
pub fn extract_tags(text: &mut String) -> Vec<Tag> {
    let chars: Vec<char> = text.chars().collect();
    let mut tags = Vec::new();
    let mut rest = String::new();
    let mut i = 0;
    while i < chars.len() {
        let at_word_start = i == 0 || chars[i - 1].is_whitespace();
        if at_word_start {
            if let Some((tag, end)) = parse_tag(&chars, i) {
                tags.push(tag);
                i = end;
                if i < chars.len() && chars[i] == ' ' {
                    i += 1; // swallow the separating space
                }
                continue;
            }
        }
        rest.push(chars[i]);
        i += 1;
    }
    if !tags.is_empty() {
        *text = rest;
    }
    tags
}
 
pub fn parse_tag(c: &[char], start: usize) -> Option<(Tag, usize)> {
    let mut i = start;
    while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '-') {
        i += 1;
    }
    if i == start || i >= c.len() || c[i] != '=' {
        return None;
    }
    let key: String = c[start..i].iter().collect();
    i += 1;
 
    if i < c.len() && c[i] == '"' {
        let vs = i + 1;
        let close = vs + c[vs..].iter().position(|&ch| ch == '"')?;
        if close == vs {
            return None;
        }
        let value = c[vs..close].iter().collect();
        Some((Tag { key, value }, close + 1))
    } else {
        let vs = i;
        while i < c.len() && !c[i].is_whitespace() {
            i += 1;
        }
        if i == vs || i >= c.len() {
            return None; // still being typed
        }
        let value = c[vs..i].iter().collect();
        Some((Tag { key, value }, i))
    }
}
 
pub fn vertical_divider(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, height), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, DIVIDER);
}
 
// ---------- Hand-drawn icons ----------
 
pub fn paint_search_icon(p: &Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(2.0, color);
    p.circle_stroke(c - vec2(2.0, 2.0), 7.0, s);
    p.line_segment([c + vec2(3.2, 3.2), c + vec2(8.0, 8.0)], s);
}
 
pub fn paint_chevron(p: &Painter, c: Pos2, color: Color32) {
    p.add(Shape::line(
        vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)],
        Stroke::new(1.6, color),
    ));
}
 
pub fn paint_icon(p: &Painter, icon: Icon, r: Rect, color: Color32) {
    let s = Stroke::new(1.6, color);
    match icon {
        Icon::IMAGE => {
            let r = r.shrink(1.0);
            p.rect_stroke(r, CornerRadius::same(3), s, StrokeKind::Middle);
            p.circle_filled(
                pos2(r.left() + r.width() * 0.32, r.top() + r.height() * 0.32),
                1.6,
                color,
            );
            p.add(Shape::line(
                vec![
                    pos2(r.left() + 1.5, r.bottom() - 2.0),
                    pos2(r.left() + r.width() * 0.42, r.top() + r.height() * 0.55),
                    pos2(r.left() + r.width() * 0.62, r.top() + r.height() * 0.74),
                    pos2(r.left() + r.width() * 0.78, r.top() + r.height() * 0.60),
                    pos2(r.right() - 1.5, r.bottom() - 3.5),
                ],
                s,
            ));
        }
        Icon::PLAY => {
            let r = r.shrink(2.5);
            p.add(Shape::closed_line(
                vec![
                    r.left_top() + vec2(1.5, 0.0),
                    pos2(r.right(), r.center().y),
                    r.left_bottom() + vec2(1.5, 0.0),
                ],
                s,
            ));
        }
        Icon::FOLDER => {
            let r = r.shrink(1.0);
            let tab_top = r.top() + 1.5;
            let body_top = r.top() + r.height() * 0.32;
            p.add(Shape::closed_line(
                vec![
                    pos2(r.left(), tab_top),
                    pos2(r.left() + r.width() * 0.38, tab_top),
                    pos2(r.left() + r.width() * 0.50, body_top),
                    pos2(r.right(), body_top),
                    pos2(r.right(), r.bottom() - 1.5),
                    pos2(r.left(), r.bottom() - 1.5),
                ],
                s,
            ));
        }
    }
}


pub fn paint_pill(
    ui: &mut egui::Ui,
    tag: &str,
    theme: &Theme,
    fill: Color32,
    enabled: bool,
) -> bool {
    return false;
}



pub struct EditableLabel {
    pub value: String,
    editing: bool,
    original_value: String,
}

impl EditableLabel {
    pub fn new(value: String) -> Self {
        Self {
            original_value: value.clone(),
            value,
            editing: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        if self.editing {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.value)
                    .desired_width(ui.available_width())
            );

            if response.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
            {
                self.editing = false;
                changed = self.value != self.original_value;
            }

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.value = self.original_value.clone();
                self.editing = false;
            }
        } else {
            let response = ui.add(
                egui::Label::new(&self.value)
                    .sense(egui::Sense::click())
                    .truncate()
            );

            if response.clicked() {
                self.original_value = self.value.clone();
                self.editing = true;
                ui.memory_mut(|mem| mem.request_focus(response.id));
            }
        }

        changed
    }
}
