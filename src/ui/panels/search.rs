// use std::sync::Arc;
//
// use eframe::egui::{
//     self, pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, Key, Painter, Pos2, Rect,
//     RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
// };
// use egui::{Frame, Margin, Shadow};
//
// use crate::ui::{panels::Screen, theme};
//
// // Shared metrics so every control in the header lines up.
// const CONTROL_H: f32 = 40.0;
// const RADIUS: u8 = 10;
// const INSET: f32 = 4.0;
// const INNER_RADIUS: u8 = RADIUS - INSET as u8;
//
// // Responsive limits: the header compacts between these values as width shrinks.
// const FONT_SIZE: f32 = 15.0;
// const MIN_FONT_SIZE: f32 = 11.0;
// const SEG_PAD: f32 = 16.0;
// const MIN_SEG_PAD: f32 = 8.0;
// const SORT_PAD: f32 = 14.0;
// const MIN_SORT_PAD: f32 = 10.0;
//
// const ROW_GAP: f32 = 8.0; // between filter tabs and sort dropdown
// const STACK_GAP: f32 = 10.0; // between search bar and the bottom row
// const PREFIX_GAP: f32 = 6.0;
// const CHEVRON_GAP: f32 = 10.0;
// const CHEVRON_W: f32 = 10.0;
// const POPUP_MIN_W: f32 = 140.0;
//
// const SEARCH_ICON_SIZE: f32 = 18.0;
// const SEARCH_LEFT: f32 = 12.0 + SEARCH_ICON_SIZE + 10.0; // where chips / text start
// const SEARCH_CLEAR_PAD: f32 = 36.0; // right padding when the clear button is shown
// const SEARCH_MIN_TEXT_W: f32 = 60.0;
//
// #[allow(non_camel_case_types)]
// #[derive(Clone, Copy, PartialEq, Eq)]
// pub enum MediaFilter {
//     ALL,
//     IMAGES,
//     VIDEOS,
//     ALBUMS,
// }
//
// impl MediaFilter {
//     const ALL_FILTERS: [Self; 4] = [Self::ALL, Self::IMAGES, Self::VIDEOS, Self::ALBUMS];
//
//     fn label(self) -> &'static str {
//         match self {
//             Self::ALL => "All",
//             Self::IMAGES => "Images",
//             Self::VIDEOS => "Videos",
//             Self::ALBUMS => "Albums",
//         }
//     }
// }
//
// #[allow(non_camel_case_types)]
// #[derive(Clone, Copy, PartialEq, Eq)]
// pub enum MediaSort {
//     NEWEST,
//     OLDEST,
//     NAME,
//     SIZE,
// }
//
// impl MediaSort {
//     const ALL: [Self; 4] = [Self::NEWEST, Self::OLDEST, Self::NAME, Self::SIZE];
//
//     fn label(self) -> &'static str {
//         match self {
//             Self::NEWEST => "Newest",
//             Self::OLDEST => "Oldest",
//             Self::NAME => "Name",
//             Self::SIZE => "Size",
//         }
//     }
// }
//
// // ─────────────────────────── responsive layout ────────────────────────────
//
// /// How compact the bottom row is drawn this frame.
// #[derive(Clone, Copy)]
// struct RowLayout {
//     font_size: f32,
//     seg_pad: f32,
//     sort_pad: f32,
//     show_prefix: bool,
// }
//
// impl RowLayout {
//     const FULL: Self = Self {
//         font_size: FONT_SIZE,
//         seg_pad: SEG_PAD,
//         sort_pad: SORT_PAD,
//         show_prefix: true,
//     };
//     const MIN: Self = Self {
//         font_size: MIN_FONT_SIZE,
//         seg_pad: MIN_SEG_PAD,
//         sort_pad: MIN_SORT_PAD,
//         show_prefix: false,
//     };
// }
//
// /// Text widths measured once at `size`; scaled linearly for other font sizes.
// struct TextMetrics {
//     size: f32,
//     filters: [f32; 4],
//     prefix: f32,
//     value_max: f32,
// }
//
// impl TextMetrics {
//     fn measure(ui: &Ui, size: f32) -> Self {
//         let font = FontId::proportional(size);
//         let w = |s: &str| {
//             ui.painter()
//                 .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
//                 .size()
//                 .x
//         };
//         let mut filters = [0.0; 4];
//         for (i, f) in MediaFilter::ALL_FILTERS.iter().enumerate() {
//             filters[i] = w(f.label());
//         }
//         // Reserve room for the widest sort label so the control doesn't jump when it changes.
//         let value_max = MediaSort::ALL.iter().map(|s| w(s.label())).fold(0.0, f32::max);
//         Self { size, filters, prefix: w("Sort by"), value_max }
//     }
//
//     fn k(&self, l: &RowLayout) -> f32 {
//         l.font_size / self.size
//     }
//
//     fn filter_w(&self, l: &RowLayout) -> f32 {
//         let k = self.k(l);
//         INSET * 2.0 + self.filters.iter().map(|w| w * k + 2.0 * l.seg_pad).sum::<f32>()
//     }
//
//     fn sort_w(&self, l: &RowLayout) -> f32 {
//         let k = self.k(l);
//         let prefix = if l.show_prefix { self.prefix * k + PREFIX_GAP } else { 0.0 };
//         2.0 * l.sort_pad + prefix + self.value_max * k + CHEVRON_GAP + CHEVRON_W
//     }
//
//     fn row_w(&self, l: &RowLayout) -> f32 {
//         self.filter_w(l) + ROW_GAP + self.sort_w(l)
//     }
// }
//
// fn lerp(a: f32, b: f32, t: f32) -> f32 {
//     a + (b - a) * t
// }
//
// /// Pick the roomiest layout that fits `avail`. Compaction order:
// /// 1. hide the "Sort by" prefix, 2. shrink paddings, 3. shrink the font.
// fn fit_row(m: &TextMetrics, avail: f32) -> RowLayout {
//     let mut l = RowLayout::FULL;
//     if m.row_w(&l) <= avail {
//         return l;
//     }
//
//     l.show_prefix = false;
//     let loose = m.row_w(&l);
//     if loose <= avail {
//         return l;
//     }
//
//     let tight_l = RowLayout { seg_pad: MIN_SEG_PAD, sort_pad: MIN_SORT_PAD, ..l };
//     let tight = m.row_w(&tight_l);
//     if tight <= avail {
//         let t = (avail - tight) / (loose - tight);
//         l.seg_pad = lerp(MIN_SEG_PAD, SEG_PAD, t);
//         l.sort_pad = lerp(MIN_SORT_PAD, SORT_PAD, t);
//         return l;
//     }
//
//     let min = m.row_w(&RowLayout::MIN);
//     let t = if tight > min { ((avail - min) / (tight - min)).clamp(0.0, 1.0) } else { 0.0 };
//     RowLayout { font_size: lerp(MIN_FONT_SIZE, FONT_SIZE, t), ..RowLayout::MIN }
// }
//
// // ───────────────────────────────── header ─────────────────────────────────
//
// pub struct Header {
//     pub query: String,
//     pub tags: Vec<String>,
//     pub filter: usize,
//     pub sort: MediaSort,
//     sort_open: bool,
// }
//
// impl Header {
//     pub fn new() -> Self {
//         Self {
//             query: String::new(),
//             tags: Vec::new(),
//             filter: 0,
//             sort: MediaSort::NEWEST,
//             sort_open: false,
//         }
//     }
//
//     /// Smallest size the header can be laid out in without clipping.
//     /// Measured from the active fonts, so it stays correct if you change them.
//     pub fn min_size(ui: &Ui) -> Vec2 {
//         let m = TextMetrics::measure(ui, MIN_FONT_SIZE);
//         let row = m.row_w(&RowLayout::MIN);
//         let search = SEARCH_LEFT + SEARCH_MIN_TEXT_W + SEARCH_CLEAR_PAD;
//         vec2(row.max(search).ceil(), CONTROL_H * 2.0 + STACK_GAP)
//     }
//
//     /// One border rule for every control: subtle at rest, stronger on hover, accent when active.
//     fn control_stroke(&self, hovered: bool, active: bool) -> Stroke {
//         let t = &self.theme;
//         let color = if active {
//             t.accent
//         } else if hovered {
//             t.border
//         } else {
//             t.border_subtle
//         };
//         Stroke::new(1.0, color)
//     }
//
//     fn paint_control_bg(&self, painter: &Painter, rect: Rect, hovered: bool, active: bool) {
//         let fill = if hovered && !active { self.theme.surface_hover } else { self.theme.surface };
//         painter.rect(
//             rect,
//             CornerRadius::same(RADIUS),
//             fill,
//             self.control_stroke(hovered, active),
//             StrokeKind::Inside,
//         );
//     }
//
//     // ───────────────────────────── search bar ─────────────────────────────
//
//     fn search_bar(&mut self, ui: &mut Ui, width: f32, font_size: f32) -> bool {
//         let visuals = ui.visuals();
//
//         let (rect, bg_resp) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::click());
//         let text_id = bg_resp.id.with("text");
//
//         let hovered = ui.rect_contains_pointer(rect);
//         let focused = ui.memory(|m| m.has_focus(text_id));
//
//         if hovered {
//             ui.ctx().set_cursor_icon(CursorIcon::Text);
//         }
//
//         // Clip to the control (plus room for the glow) so nothing bleeds out when narrow.
//         let painter = ui.painter().with_clip_rect(rect.expand(10.0).intersect(ui.clip_rect()));
//         if focused {
//             // soft accent glow when focused
//             let glow = Shadow {
//                 offset: [0, 0],
//                 blur: 8,
//                 spread: 0,
//                 color: visuals.hyperlink_color.gamma_multiply(0.25),
//             };
//             painter.add(glow.as_shape(rect, CornerRadius::same(RADIUS)));
//         }
//         // the search field never takes the hover fill, it only reacts with its border
//         painter.rect(
//             rect,
//             CornerRadius::same(RADIUS),
//             visuals.window_fill,
//             self.control_stroke(hovered, focused),
//             StrokeKind::Inside,
//         );
//         let painter = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
//
//         // magnifying glass
//         let icon_center = pos2(rect.left() + 12.0 + SEARCH_ICON_SIZE / 2.0, rect.center().y);
//         let icon_color = if focused { 
//             visuals.weak_text_color() 
//         } else { 
//             visuals.code_bg_color 
//         };
//         Header::paint_magnifier(&painter, icon_center, SEARCH_ICON_SIZE, icon_color);
//
//         // clear button (clears text and tags)
//         let mut right_pad = 12.0;
//         if !self.query.is_empty() || !self.tags.is_empty() {
//             let x_center = pos2(rect.right() - 20.0, rect.center().y);
//             let x_rect = Rect::from_center_size(x_center, vec2(24.0, 24.0));
//             let x_resp = ui
//                 .interact(x_rect, bg_resp.id.with("clear"), Sense::click())
//                 .on_hover_cursor(CursorIcon::PointingHand);
//             if x_resp.hovered() {
//                 painter.circle_filled(x_center, 11.0, t.surface_hover);
//             }
//             let c = if x_resp.hovered() { t.text } else { t.text_muted };
//             Header::paint_x(&painter, x_center, 4.5, Stroke::new(1.6, c));
//             if x_resp.clicked() {
//                 self.query.clear();
//                 self.tags.clear();
//                 ui.memory_mut(|m| m.request_focus(text_id));
//             }
//             right_pad = SEARCH_CLEAR_PAD;
//         }
//
//         // tag chips
//         let font = FontId::proportional((font_size - 1.0).max(MIN_FONT_SIZE));
//         let chip_h = CONTROL_H - INSET * 2.0 - 2.0;
//         let chip_radius = CornerRadius::same(INNER_RADIUS);
//         let mut x = rect.left() + SEARCH_LEFT;
//         let mut remove: Option<usize> = None;
//
//         for (i, tag) in self.tags.iter().enumerate() {
//             let galley = painter.layout_no_wrap(tag.clone(), font.clone(), t.text);
//             let pad = 10.0;
//             let x_size = 16.0;
//             let w = pad + galley.size().x + 6.0 + x_size + 4.0;
//             let chip = Rect::from_min_size(
//                 pos2(x, rect.center().y - chip_h / 2.0),
//                 vec2(w, chip_h),
//             );
//
//             // Keep room for typing; hide chips that don't fit.
//             if chip.right() > rect.right() - right_pad - SEARCH_MIN_TEXT_W {
//                 break;
//             }
//
//             painter.rect(
//                 chip,
//                 chip_radius,
//                 t.accent_soft,
//                 Stroke::new(1.0, t.accent.gamma_multiply(0.5)),
//                 StrokeKind::Inside,
//             );
//             painter.galley(
//                 pos2(chip.left() + pad, chip.center().y - galley.size().y / 2.0),
//                 galley,
//                 t.text,
//             );
//
//             // chip's own × button
//             let xc = pos2(chip.right() - 4.0 - x_size / 2.0, chip.center().y);
//             let xr = Rect::from_center_size(xc, vec2(x_size, x_size));
//             let xresp = ui
//                 .interact(xr, text_id.with(("chip", i)), Sense::click())
//                 .on_hover_cursor(CursorIcon::PointingHand);
//             if xresp.hovered() {
//                 painter.circle_filled(xc, x_size / 2.0, t.accent.gamma_multiply(0.35));
//             }
//             Header::paint_x(&painter, xc, 3.0, Stroke::new(1.4, t.text));
//             if xresp.clicked() {
//                 remove = Some(i);
//             }
//
//             x = chip.right() + 6.0;
//         }
//         if let Some(i) = remove {
//             self.tags.remove(i);
//         }
//
//         // Backspace on an empty field removes the last chip.
//         if focused && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::Backspace)) {
//             self.tags.pop();
//         }
//
//         // text field, starts after the chips and never extends past the control
//         let text_font = FontId::proportional(font_size);
//         let row_height = painter
//             .layout_no_wrap("Ag".to_owned(), text_font.clone(), t.text)
//             .size()
//             .y;
//         let right = rect.right() - right_pad;
//         let left = x.min(right);
//         let text_rect = Rect::from_min_max(
//             pos2(left, rect.center().y - row_height / 2.0),
//             pos2(right.max(left), rect.center().y + row_height / 2.0),
//         );
//         let hint = if self.tags.is_empty() { "Search..." } else { "" };
//         let resp = ui.put(
//             text_rect,
//             TextEdit::singleline(&mut self.query)
//                 .id(text_id)
//                 .frame(Frame::NONE)
//                 .margin(Margin::ZERO)
//                 .font(text_font)
//                 .text_color(t.text)
//                 .hint_text(RichText::new(hint).color(t.text_muted))
//                 .desired_width(text_rect.width()),
//         );
//
//         // Turn every finished tag="..." into a chip.
//         if resp.changed() && Header::extract_tags(&mut self.query, &mut self.tags) {
//             ui.ctx().request_repaint();
//         }
//
//         if bg_resp.clicked() {
//             resp.request_focus();
//         }
//
//         resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
//     }
//
//     // ──────────────────────────── filter tabs ─────────────────────────────
//
//     fn filter_tabs(&mut self, ui: &mut Ui, rect: Rect, layout: RowLayout) {
//         let t = self.theme.clone();
//         let id = ui.id().with("filter_tabs");
//         let font = FontId::proportional(layout.font_size);
//         let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
//
//         self.paint_control_bg(&painter, rect, false, false);
//
//         let galleys: Vec<_> = MediaFilter::ALL_FILTERS
//             .iter()
//             .map(|f| painter.layout_no_wrap(f.label().to_owned(), font.clone(), t.text))
//             .collect();
//         let natural: Vec<f32> = galleys.iter().map(|g| g.size().x + layout.seg_pad * 2.0).collect();
//
//         // Segments use their natural width; below the minimum they shrink proportionally.
//         let inner_w = (rect.width() - INSET * 2.0).max(0.0);
//         let inner_h = (rect.height() - INSET * 2.0).max(0.0);
//         let natural_sum: f32 = natural.iter().sum();
//         let scale = if natural_sum > 0.0 { (inner_w / natural_sum).min(1.0) } else { 1.0 };
//
//         let mut x = rect.left() + INSET;
//         let segs: Vec<Rect> = natural
//             .iter()
//             .map(|w| {
//                 let width = w * scale;
//                 let r = Rect::from_min_size(pos2(x, rect.top() + INSET), vec2(width, inner_h));
//                 x += width;
//                 r
//             })
//             .collect();
//
//         // Sliding selection pill. Animate the index, not pixel positions, so the pill
//         // follows the segments instantly while the window is being resized.
//         let n = segs.len();
//         self.filter = self.filter.min(n - 1);
//         let pos = ui.ctx().animate_value_with_time(id.with("indicator"), self.filter as f32, 0.15);
//         let i0 = (pos.max(0.0).floor() as usize).min(n - 1);
//         let i1 = (i0 + 1).min(n - 1);
//         let f = pos - i0 as f32;
//         let indicator = Rect::from_min_max(
//             pos2(lerp(segs[i0].left(), segs[i1].left(), f), segs[i0].top()),
//             pos2(lerp(segs[i0].right(), segs[i1].right(), f), segs[i0].bottom()),
//         );
//         painter.rect(
//             indicator,
//             CornerRadius::same(INNER_RADIUS),
//             t.surface_active,
//             Stroke::new(1.0, t.border),
//             StrokeKind::Inside,
//         );
//
//         for (i, (seg, galley)) in segs.iter().zip(galleys).enumerate() {
//             let resp = ui
//                 .interact(*seg, id.with(("seg", i)), Sense::click())
//                 .on_hover_cursor(CursorIcon::PointingHand);
//             if resp.clicked() {
//                 self.filter = i;
//             }
//
//             let selected = self.filter == i;
//             let color = if selected {
//                 t.text
//             } else if resp.hovered() {
//                 t.text_secondary
//             } else {
//                 t.text_muted
//             };
//             let pos = seg.center() - galley.size() / 2.0;
//             painter
//                 .with_clip_rect(seg.intersect(painter.clip_rect()))
//                 .galley_with_override_text_color(pos, galley, color);
//         }
//     }
//
//     // ─────────────────────────── sort dropdown ────────────────────────────
//
//     fn sort_dropdown(&mut self, ui: &mut Ui, rect: Rect, layout: RowLayout) {
//         let t = self.theme.clone();
//         let id = ui.id().with("sort_dropdown");
//         let font = FontId::proportional(layout.font_size);
//         let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
//
//         let resp = ui
//             .interact(rect, id, Sense::click())
//             .on_hover_cursor(CursorIcon::PointingHand);
//         if resp.clicked() {
//             self.sort_open = !self.sort_open;
//         }
//
//         self.paint_control_bg(&painter, rect, resp.hovered(), self.sort_open);
//
//         let cy = rect.center().y;
//         let mut x = rect.left() + layout.sort_pad;
//
//         if layout.show_prefix {
//             let prefix = painter.layout_no_wrap("Sort by".to_owned(), font.clone(), t.text_muted);
//             let ps = prefix.size();
//             painter.galley(pos2(x, cy - ps.y / 2.0), prefix, t.text_muted);
//             x += ps.x + PREFIX_GAP;
//         }
//
//         // Chevron is pinned to the right edge; the value is clipped before it if space runs out.
//         let chevron_c = pos2(rect.right() - layout.sort_pad - CHEVRON_W / 2.0, cy);
//         let value = painter.layout_no_wrap(self.sort.label().to_owned(), font, t.text);
//         let vs = value.size();
//         let value_right = (chevron_c.x - CHEVRON_W / 2.0 - CHEVRON_GAP / 2.0).max(x);
//         let value_clip = Rect::from_min_max(pos2(x, rect.top()), pos2(value_right, rect.bottom()))
//             .intersect(painter.clip_rect());
//         painter
//             .with_clip_rect(value_clip)
//             .galley(pos2(x, cy - vs.y / 2.0), value, t.text);
//
//         let open_t = ui.ctx().animate_bool_with_time(id.with("chev"), self.sort_open, 0.12);
//         Header::paint_chevron(&painter, chevron_c, open_t, t.text_secondary);
//
//         if !self.sort_open {
//             return;
//         }
//
//         // Popup is at least POPUP_MIN_W wide and right-aligned with the control.
//         let popup_w = rect.width().max(POPUP_MIN_W);
//         let popup_pos = pos2(rect.right() - popup_w, rect.bottom() + 6.0);
//
//         let area = egui::Area::new(id.with("popup"))
//             .order(egui::Order::Foreground)
//             .fixed_pos(popup_pos)
//             .show(ui.ctx(), |ui| {
//                 Frame::new()
//                     .fill(t.information)
//                     .stroke(Stroke::new(1.0, t.border))
//                     .corner_radius(CornerRadius::same(RADIUS))
//                     .inner_margin(Margin::same(INSET as i8))
//                     .shadow(Shadow {
//                         offset: [0, 4],
//                         blur: 16,
//                         spread: 0,
//                         color: Color32::from_black_alpha(90),
//                     })
//                     .show(ui, |ui| {
//                         ui.spacing_mut().item_spacing.y = 2.0;
//                         let w = popup_w - INSET * 2.0;
//                         for s in MediaSort::ALL {
//                             let (row, item) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
//                             let item = item.on_hover_cursor(CursorIcon::PointingHand);
//                             let selected = self.sort == s;
//
//                             if item.hovered() {
//                                 ui.painter().rect_filled(
//                                     row,
//                                     CornerRadius::same(INNER_RADIUS),
//                                     t.surface_hover,
//                                 );
//                             }
//                             let color = if selected { t.text } else { t.text_secondary };
//                             let g = ui.painter().layout_no_wrap(
//                                 s.label().to_owned(),
//                                 FontId::proportional(14.0),
//                                 color,
//                             );
//                             ui.painter().galley(
//                                 pos2(row.left() + 10.0, row.center().y - g.size().y / 2.0),
//                                 g,
//                                 color,
//                             );
//                             if selected {
//                                 Header::paint_check(
//                                     ui.painter(),
//                                     pos2(row.right() - 14.0, row.center().y),
//                                     t.accent,
//                                 );
//                             }
//
//                             if item.clicked() {
//                                 self.sort = s;
//                                 self.sort_open = false;
//                             }
//                         }
//                     });
//             });
//
//         let clicked_outside = ui.input(|i| i.pointer.any_click())
//             && !area.response.contains_pointer()
//             && !resp.clicked();
//         if clicked_outside || ui.input(|i| i.key_pressed(Key::Escape)) {
//             self.sort_open = false;
//         }
//     }
//
//     // ───────────────────────────── painters ───────────────────────────────
//
//     fn paint_magnifier(painter: &Painter, center: Pos2, size: f32, color: Color32) {
//         let r = size * 0.30;
//         let c = center + vec2(-size * 0.08, -size * 0.08);
//         painter.circle_stroke(c, r, Stroke::new(2.0, color));
//         let dir = vec2(1.0, 1.0).normalized();
//         painter.line_segment([c + dir * r, c + dir * (r + size * 0.30)], Stroke::new(2.2, color));
//     }
//
//     fn paint_x(painter: &Painter, c: Pos2, s: f32, stroke: Stroke) {
//         painter.line_segment([c + vec2(-s, -s), c + vec2(s, s)], stroke);
//         painter.line_segment([c + vec2(-s, s), c + vec2(s, -s)], stroke);
//     }
//
//     /// `open` goes 0.0 (pointing down) → 1.0 (pointing up).
//     fn paint_chevron(painter: &Painter, c: Pos2, open: f32, color: Color32) {
//         let w = 4.5;
//         let h = 2.5 * (1.0 - 2.0 * open);
//         let stroke = Stroke::new(1.8, color);
//         painter.line_segment([c + vec2(-w, -h), c + vec2(0.0, h)], stroke);
//         painter.line_segment([c + vec2(0.0, h), c + vec2(w, -h)], stroke);
//     }
//
//     fn paint_check(painter: &Painter, c: Pos2, color: Color32) {
//         let stroke = Stroke::new(1.8, color);
//         painter.line_segment([c + vec2(-4.5, 0.0), c + vec2(-1.5, 3.0)], stroke);
//         painter.line_segment([c + vec2(-1.5, 3.0), c + vec2(4.5, -3.5)], stroke);
//     }
//
//     fn extract_tags(query: &mut String, tags: &mut Vec<String>) -> bool {
//         let mut found = false;
//         while let Some(start) = query.find("tag=\"") {
//             let value_start = start + 5;
//             let Some(len) = query[value_start..].find('"') else { break }; // wait for the closing quote
//             let value = query[value_start..value_start + len].trim().to_string();
//             query.replace_range(start..value_start + len + 1, "");
//             if !value.is_empty() && !tags.contains(&value) {
//                 tags.push(value);
//             }
//             found = true;
//         }
//         if found {
//             *query = query.trim_start().to_string();
//         }
//         found
//     }
// }
//
// impl Screen for Header {
//     fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
//         ui.vertical(|ui| {
//             ui.spacing_mut().item_spacing = vec2(ROW_GAP, STACK_GAP);
//
//             let avail = ui.available_width().max(0.0);
//             let layout = fit_row(&TextMetrics::measure(ui, FONT_SIZE), avail);
//
//             self.search_bar(ui, avail, layout.font_size);
//
//             // Bottom row: one rect for the whole row, split explicitly so both
//             // controls always stay inside the available width.
//             let (row, _) = ui.allocate_exact_size(vec2(avail, CONTROL_H), Sense::hover());
//             let m = TextMetrics::measure(ui, layout.font_size);
//             let sort_w = m.sort_w(&layout).min(row.width());
//             let filter_w = m
//                 .filter_w(&layout)
//                 .min((row.width() - sort_w - ROW_GAP).max(0.0));
//
//             let filter_rect = Rect::from_min_size(row.min, vec2(filter_w, CONTROL_H));
//             let sort_rect = Rect::from_min_size(
//                 pos2(row.right() - sort_w, row.top()),
//                 vec2(sort_w, CONTROL_H),
//             );
//
//             self.filter_tabs(ui, filter_rect, layout);
//             self.sort_dropdown(ui, sort_rect, layout);
//         });
//
//         Vec::new()
//     }
// }
