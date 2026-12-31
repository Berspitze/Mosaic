use std::sync::Arc;

use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, Frame, Key, Margin, Painter,
    Pos2, Rect, RichText, Sense, Shadow, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::ui::{
    panels::{Screen},
    theme::{Colors, Theme},
};

// ────────────────────────────── filter & sort ─────────────────────────────

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaFilter {
    ALL,
    IMAGES,
    VIDEOS,
    ALBUMS,
}

impl MediaFilter {
    // add new tabs here and in label()
    const OPTIONS: [Self; 4] = [Self::ALL, Self::IMAGES, Self::VIDEOS, Self::ALBUMS];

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaSort {
    NEWEST,
    OLDEST,
    NAME,
    SIZE,
}

impl MediaSort {
    // add new sort types here and in label()
    const OPTIONS: [Self; 4] = [Self::NEWEST, Self::OLDEST, Self::NAME, Self::SIZE];

    fn label(self) -> &'static str {
        match self {
            Self::NEWEST => "Newest",
            Self::OLDEST => "Oldest",
            Self::NAME => "Name",
            Self::SIZE => "Size",
        }
    }
}

// ───────────────────────────────── sizing ─────────────────────────────────

/// Every dimension, recomputed each frame. Change the look here.
#[derive(Clone, Copy)]
struct Size {
    scale: f32,

    // controls
    height: f32,
    radius: f32,
    inset: f32,
    row_gap: f32,
    stack_gap: f32,

    // search bar
    icon: f32,
    text_left: f32, // where chips / text start
    clear_pad: f32, // right padding when the clear button is shown
    min_text: f32,

    // bottom row
    font: f32,
    seg_pad: f32,
    sort_pad: f32,
    prefix: bool, // show "Sort by"
    prefix_gap: f32,
    chevron: f32,
    chevron_gap: f32,

    // popup
    popup_width: f32,
    item_height: f32,
    item_font: f32,
}

impl Size {
    /// 1.0 up to 640 wide, grows to 1.25 at 800 wide, shrinks to 0.7 when short.
    fn new(width: f32, height: f32) -> Self {
        let width_scale = (width / 640.0).clamp(1.0, 1.25);
        let height_scale = height / 90.0; // two 40px controls + 10px gap
        Self::scaled(width_scale.min(height_scale).max(0.7))
    }

    fn scaled(k: f32) -> Self {
        Self {
            scale: k,
            height: 40.0 * k,
            radius: 10.0 * k,
            inset: 4.0 * k,
            row_gap: 8.0 * k,
            stack_gap: 10.0 * k,
            icon: 18.0 * k,
            text_left: 40.0 * k,
            clear_pad: 36.0 * k,
            min_text: 60.0 * k,
            font: 15.0 * k,
            seg_pad: 16.0 * k,
            sort_pad: 14.0 * k,
            prefix: true,
            prefix_gap: 6.0 * k,
            chevron: 10.0 * k,
            chevron_gap: 10.0 * k,
            popup_width: 140.0 * k,
            item_height: 32.0 * k,
            item_font: 14.0 * k,
        }
    }

    /// Tightest version of the bottom row, used when width runs out.
    fn compact(self) -> Self {
        Self {
            font: (11.0 * self.scale).max(10.0),
            seg_pad: 8.0 * self.scale,
            sort_pad: 10.0 * self.scale,
            prefix: false,
            ..self
        }
    }

    fn corner(&self) -> CornerRadius {
        CornerRadius::same(self.radius.round() as u8)
    }

    fn inner_corner(&self) -> CornerRadius {
        CornerRadius::same((self.radius - self.inset).round() as u8)
    }
}

// ───────────────────────────────── search ─────────────────────────────────

pub struct Search {
    theme: Arc<Theme>,

    query: String, // residual text, tags removed
    tags: Vec<String>,
    filter: MediaFilter,
    sort: MediaSort,
    sort_open: bool,
}

impl Search {
    pub fn new(theme: Arc<Theme>) -> Self {
        return Self {
            theme,
            query: String::new(),
            tags: Vec::new(),
            filter: MediaFilter::ALL,
            sort: MediaSort::NEWEST,
            sort_open: false,
        };
    }

    // ─────────────────────────────── public ───────────────────────────────

    /// Text left in the search box, without the tags.
    pub fn query(&self) -> &str {
        self.query.trim()
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Adds tags, trimmed, skipping blanks and duplicates. Leaves `tags` empty.
    pub fn insert_tags(&mut self, tags: &mut Vec<String>) {
        for tag in tags.drain(..) {
            Self::add_tag(&mut self.tags, &tag);
        }
    }

    /// Tags and text as one string: `tag="cat" tag="4k" sunset`
    pub fn full_query(&self) -> String {
        let mut parts: Vec<String> = self.tags.iter().map(|t| format!("tag=\"{t}\"")).collect();
        if !self.query().is_empty() {
            parts.push(self.query().to_owned());
        }
        parts.join(" ")
    }

    pub fn filter(&self) -> MediaFilter {
        self.filter
    }

    pub fn sort(&self) -> MediaSort {
        self.sort
    }

    /// Smallest size the widget can be laid out in without clipping.
    pub fn min_size(ui: &Ui) -> Vec2 {
        let size = Size::scaled(0.7);
        let search = size.text_left + size.min_text + size.clear_pad;
        let width = Self::row_width(ui, size.compact()).max(search);
        vec2(width.ceil(), size.height * 2.0 + size.stack_gap)
    }

    // ───────────────────────────── search bar ─────────────────────────────

    fn search_bar(&mut self, ui: &mut Ui, width: f32, size: Size) {
        let colors = self.theme.colors.clone();
        let (rect, response) = ui.allocate_exact_size(vec2(width, size.height), Sense::click());
        let text_id = response.id.with("text");

        let hovered = ui.rect_contains_pointer(rect);
        let focused = ui.memory(|m| m.has_focus(text_id));
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }

        // background, with a soft accent glow when focused
        let glow_painter = ui.painter().with_clip_rect(rect.expand(10.0).intersect(ui.clip_rect()));
        if focused {
            let glow = Shadow {
                offset: [0, 0],
                blur: 8,
                spread: 0,
                color: colors.accent.gamma_multiply(0.25),
            };
            glow_painter.add(glow.as_shape(rect, size.corner()));
        }
        // never takes the hover fill, only reacts with its border
        glow_painter.rect(
            rect,
            size.corner(),
            colors.surface,
            Self::border(&colors, hovered, focused),
            StrokeKind::Inside,
        );

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));

        let icon_center = pos2(rect.left() + 12.0 * size.scale + size.icon / 2.0, rect.center().y);
        let icon_color = if focused { colors.text_secondary } else { colors.text_muted };
        Self::paint_magnifier(&painter, icon_center, size.icon, icon_color);

        let right_pad = self.clear_button(ui, &painter, rect, text_id, size);
        let text_start = self.chips(ui, &painter, rect, text_id, size, right_pad);

        // Backspace on an empty field removes the last chip.
        if focused && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::Backspace)) {
            self.tags.pop();
        }

        // text field: starts after the chips and never extends past the control
        let font = FontId::proportional(size.font);
        let row_h = painter.layout_no_wrap("Ag".to_owned(), font.clone(), colors.text).size().y;
        let right = rect.right() - right_pad;
        let text_rect = Rect::from_min_max(
            pos2(text_start.min(right), rect.center().y - row_h / 2.0),
            pos2(right, rect.center().y + row_h / 2.0),
        );
        let hint = if self.tags.is_empty() { "Search..." } else { "" };
        // `place`, not `put`: `put` would pull the layout cursor up and eat the gap below
        let edit = ui.place(
            text_rect,
            TextEdit::singleline(&mut self.query)
                .id(text_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(font)
                .text_color(colors.text)
                .hint_text(RichText::new(hint).size(size.font).color(colors.text_muted))
                .desired_width(text_rect.width()),
        );

        if edit.changed() && Self::extract_tags(&mut self.query, &mut self.tags) {
            ui.ctx().request_repaint();
        }
        if response.clicked() {
            edit.request_focus();
        }
    }

    /// Clears text and tags. Returns the right padding the text field should keep.
    fn clear_button(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        text_id: egui::Id,
        size: Size,
    ) -> f32 {
        if self.query.is_empty() && self.tags.is_empty() {
            return 12.0 * size.scale;
        }

        let colors = &self.theme.colors;
        let center = pos2(rect.right() - 20.0 * size.scale, rect.center().y);
        let response = ui
            .interact(
                Rect::from_center_size(center, Vec2::splat(24.0 * size.scale)),
                text_id.with("clear"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);

        if response.hovered() {
            painter.circle_filled(center, 11.0 * size.scale, colors.surface_raised);
        }
        let color = if response.hovered() { colors.text } else { colors.text_muted };
        Self::paint_x(painter, center, 4.5 * size.scale, Stroke::new(1.6, color));

        if response.clicked() {
            self.query.clear();
            self.tags.clear();
            ui.memory_mut(|m| m.request_focus(text_id));
        }
        size.clear_pad
    }

    /// Draws the tag chips. Returns the x where the text field starts.
    fn chips(
        &mut self,
        ui: &mut Ui,
        painter: &Painter,
        rect: Rect,
        text_id: egui::Id,
        size: Size,
        right_pad: f32,
    ) -> f32 {
        let colors = &self.theme.colors;
        let font = FontId::proportional((size.font - size.scale).max(10.0));
        let k = size.scale;
        let height = size.height - size.inset * 2.0 - 2.0 * k;
        let (pad, x_size) = (10.0 * k, 16.0 * k);
        let mut x = rect.left() + size.text_left;
        let mut remove = None;

        for (i, tag) in self.tags.iter().enumerate() {
            let galley = painter.layout_no_wrap(tag.clone(), font.clone(), colors.text);
            let width = pad + galley.size().x + 6.0 * k + x_size + 4.0 * k;
            let chip = Rect::from_min_size(
                pos2(x, rect.center().y - height / 2.0),
                vec2(width, height),
            );

            // keep room for typing; hide chips that don't fit
            if chip.right() > rect.right() - right_pad - size.min_text {
                break;
            }

            painter.rect(
                chip,
                size.inner_corner(),
                colors.accent.gamma_multiply(0.18),
                Stroke::new(1.0, colors.accent.gamma_multiply(0.5)),
                StrokeKind::Inside,
            );
            painter.galley(
                pos2(chip.left() + pad, chip.center().y - galley.size().y / 2.0),
                galley,
                colors.text,
            );

            // the chip's own × button
            let center = pos2(chip.right() - 4.0 * k - x_size / 2.0, chip.center().y);
            let response = ui
                .interact(
                    Rect::from_center_size(center, vec2(x_size, x_size)),
                    text_id.with(("chip", i)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.hovered() {
                painter.circle_filled(center, x_size / 2.0, colors.accent.gamma_multiply(0.35));
            }
            Self::paint_x(painter, center, 3.0 * k, Stroke::new(1.4, colors.text));
            if response.clicked() {
                remove = Some(i);
            }

            x = chip.right() + 6.0 * k;
        }

        if let Some(i) = remove {
            self.tags.remove(i);
        }
        x
    }

    // ──────────────────────────── filter tabs ─────────────────────────────

    fn filter_tabs(&mut self, ui: &mut Ui, rect: Rect, size: Size) {
        let colors = &self.theme.colors;
        let id = ui.id().with("filter_tabs");
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));

        Self::paint_control(&painter, rect, size, colors, false, false);

        let galleys = MediaFilter::OPTIONS.map(|f| {
            painter.layout_no_wrap(f.label().to_owned(), FontId::proportional(size.font), colors.text)
        });
        let widths: [f32; 4] = std::array::from_fn(|i| galleys[i].size().x + size.seg_pad * 2.0);

        // natural widths; shrink proportionally if there is not enough room
        let inner = rect.shrink(size.inset);
        let scale = (inner.width().max(0.0) / widths.iter().sum::<f32>()).min(1.0);
        let mut x = inner.left();
        let segments = widths.map(|w| {
            let r = Rect::from_min_size(pos2(x, inner.top()), vec2(w * scale, inner.height()));
            x += w * scale;
            r
        });

        // Sliding pill. Animates the index rather than pixels, so it tracks resizes instantly.
        let selected = MediaFilter::OPTIONS.iter().position(|f| *f == self.filter).unwrap_or(0);
        let pos = ui.ctx().animate_value_with_time(id.with("pill"), selected as f32, 0.15);
        let from = (pos.max(0.0) as usize).min(segments.len() - 1);
        let to = (from + 1).min(segments.len() - 1);
        let t = pos - from as f32;
        painter.rect(
            Rect::from_min_max(
                segments[from].min.lerp(segments[to].min, t),
                segments[from].max.lerp(segments[to].max, t),
            ),
            size.inner_corner(),
            colors.surface_raised,
            Stroke::new(1.0, colors.border),
            StrokeKind::Inside,
        );

        for ((filter, seg), galley) in MediaFilter::OPTIONS.into_iter().zip(segments).zip(galleys) {
            let response = ui
                .interact(seg, id.with(filter.label()), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.clicked() {
                self.filter = filter;
            }

            let color = if self.filter == filter {
                colors.text
            } else if response.hovered() {
                colors.text_secondary
            } else {
                colors.text_muted
            };
            painter
                .with_clip_rect(seg.intersect(painter.clip_rect()))
                .galley_with_override_text_color(seg.center() - galley.size() / 2.0, galley, color);
        }
    }

    // ─────────────────────────── sort dropdown ────────────────────────────

    fn sort_dropdown(&mut self, ui: &mut Ui, rect: Rect, size: Size) {
        let colors = &self.theme.colors;
        let id = ui.id().with("sort_dropdown");
        let font = FontId::proportional(size.font);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));

        let response = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.clicked() {
            self.sort_open = !self.sort_open;
        }

        Self::paint_control(&painter, rect, size, colors, response.hovered(), self.sort_open);

        let cy = rect.center().y;
        let mut x = rect.left() + size.sort_pad;

        if size.prefix {
            let prefix = painter.layout_no_wrap("Sort by".to_owned(), font.clone(), colors.text_muted);
            let prefix_size = prefix.size();
            painter.galley(pos2(x, cy - prefix_size.y / 2.0), prefix, colors.text_muted);
            x += prefix_size.x + size.prefix_gap;
        }

        // chevron is pinned right; the value is clipped before it if space runs out
        let chevron = pos2(rect.right() - size.sort_pad - size.chevron / 2.0, cy);
        let value = painter.layout_no_wrap(self.sort.label().to_owned(), font, colors.text);
        let value_right = (chevron.x - size.chevron / 2.0 - size.chevron_gap / 2.0).max(x);
        let clip = Rect::from_min_max(pos2(x, rect.top()), pos2(value_right, rect.bottom()));
        painter
            .with_clip_rect(clip.intersect(painter.clip_rect()))
            .galley(pos2(x, cy - value.size().y / 2.0), value, colors.text);

        let openness = ui.ctx().animate_bool_with_time(id.with("chevron"), self.sort_open, 0.12);
        Self::paint_chevron(&painter, chevron, size.scale, openness, colors.text_secondary);

        if self.sort_open {
            self.sort_popup(ui, rect, &response, size);
        }
    }

    fn sort_popup(&mut self, ui: &mut Ui, anchor: Rect, button: &egui::Response, size: Size) {
        let colors = self.theme.colors.clone();
        let width = anchor.width().max(size.popup_width);

        // right-aligned under the button
        let area = egui::Area::new(button.id.with("popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(anchor.right() - width, anchor.bottom() + 6.0 * size.scale))
            .show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(colors.surface)
                    .stroke(Stroke::new(1.0, colors.border))
                    .corner_radius(size.corner())
                    .inner_margin(Margin::same(size.inset.round() as i8))
                    .shadow(Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(90),
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for sort in MediaSort::OPTIONS {
                            self.sort_item(ui, &colors, sort, width - size.inset * 2.0, size);
                        }
                    });
            });

        let clicked_outside = ui.input(|i| i.pointer.any_click())
            && !area.response.contains_pointer()
            && !button.clicked();
        if clicked_outside || ui.input(|i| i.key_pressed(Key::Escape)) {
            self.sort_open = false;
        }
    }

    fn sort_item(&mut self, ui: &mut Ui, colors: &Colors, sort: MediaSort, width: f32, size: Size) {
        let (row, response) = ui.allocate_exact_size(vec2(width, size.item_height), Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let selected = self.sort == sort;

        if response.hovered() {
            ui.painter()
                .rect_filled(row, size.inner_corner(), colors.surface_raised);
        }

        let color = if selected { colors.text } else { colors.text_secondary };
        ui.painter().text(
            pos2(row.left() + 10.0 * size.scale, row.center().y),
            egui::Align2::LEFT_CENTER,
            sort.label(),
            FontId::proportional(size.item_font),
            color,
        );
        if selected {
            Self::paint_check(ui.painter(), pos2(row.right() - 14.0 * size.scale, row.center().y), size.scale, colors.accent);
        }

        if response.clicked() {
            self.sort = sort;
            self.sort_open = false;
        }
    }

    // ─────────────────────────────── layout ───────────────────────────────

    fn text_width(ui: &Ui, text: &str, size: f32) -> f32 {
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::proportional(size), Color32::WHITE)
            .size()
            .x
    }

    fn filter_width(ui: &Ui, size: Size) -> f32 {
        size.inset * 2.0
            + MediaFilter::OPTIONS
                .iter()
                .map(|f| Self::text_width(ui, f.label(), size.font) + size.seg_pad * 2.0)
                .sum::<f32>()
    }

    fn sort_width(ui: &Ui, size: Size) -> f32 {
        // room for the widest label, so the button doesn't jump when the sort changes
        let value = MediaSort::OPTIONS
            .iter()
            .map(|s| Self::text_width(ui, s.label(), size.font))
            .fold(0.0, f32::max);
        let prefix = if size.prefix {
            Self::text_width(ui, "Sort by", size.font) + size.prefix_gap
        } else {
            0.0
        };
        size.sort_pad * 2.0 + prefix + value + size.chevron_gap + size.chevron
    }

    fn row_width(ui: &Ui, size: Size) -> f32 {
        Self::filter_width(ui, size) + size.row_gap + Self::sort_width(ui, size)
    }

    /// Roomiest row that fits. Compacts in order: "Sort by" prefix, paddings, font.
    fn fit_row(ui: &Ui, full: Size, avail: f32) -> Size {
        if Self::row_width(ui, full) <= avail {
            return full;
        }

        let loose = Size { prefix: false, ..full };
        let loose_w = Self::row_width(ui, loose);
        if loose_w <= avail {
            return loose;
        }

        let min = full.compact();
        let tight = Size { font: full.font, ..min };
        let tight_w = Self::row_width(ui, tight);
        if tight_w <= avail {
            let t = (avail - tight_w) / (loose_w - tight_w);
            return Size {
                seg_pad: egui::lerp(min.seg_pad..=full.seg_pad, t),
                sort_pad: egui::lerp(min.sort_pad..=full.sort_pad, t),
                ..loose
            };
        }

        let min_w = Self::row_width(ui, min);
        let t = ((avail - min_w) / (tight_w - min_w)).clamp(0.0, 1.0);
        Size { font: egui::lerp(min.font..=full.font, t), ..min }
    }

    // ────────────────────────────── painting ──────────────────────────────

    /// One border rule for every control: subtle at rest, stronger on hover, accent when active.
    fn border(colors: &Colors, hovered: bool, active: bool) -> Stroke {
        let color = if active {
            colors.accent
        } else if hovered {
            colors.border
        } else {
            colors.border_subtle
        };
        Stroke::new(1.0, color)
    }

    fn paint_control(
        painter: &Painter,
        rect: Rect,
        size: Size,
        colors: &Colors,
        hovered: bool,
        active: bool,
    ) {
        let fill = if hovered && !active { colors.surface_raised } else { colors.surface };
        painter.rect(
            rect,
            size.corner(),
            fill,
            Self::border(colors, hovered, active),
            StrokeKind::Inside,
        );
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

    /// `open` goes 0.0 (pointing down) → 1.0 (pointing up).
    fn paint_chevron(painter: &Painter, c: Pos2, k: f32, open: f32, color: Color32) {
        let (w, h) = (4.5 * k, 2.5 * k * (1.0 - 2.0 * open));
        let stroke = Stroke::new(1.8, color);
        painter.line_segment([c + vec2(-w, -h), c + vec2(0.0, h)], stroke);
        painter.line_segment([c + vec2(0.0, h), c + vec2(w, -h)], stroke);
    }

    fn paint_check(painter: &Painter, c: Pos2, k: f32, color: Color32) {
        let stroke = Stroke::new(1.8, color);
        painter.line_segment([c + vec2(-4.5, 0.0) * k, c + vec2(-1.5, 3.0) * k], stroke);
        painter.line_segment([c + vec2(-1.5, 3.0) * k, c + vec2(4.5, -3.5) * k], stroke);
    }

    // ──────────────────────────────── tags ────────────────────────────────

    /// The one rule for adding a tag, typed or inserted.
    /// Duplicates ignore case; the first spelling is kept.
    fn add_tag(tags: &mut Vec<String>, tag: &str) {
        let tag = tag.trim();
        let lower = tag.to_lowercase();
        if !tag.is_empty() && !tags.iter().any(|t| t.to_lowercase() == lower) {
            tags.push(lower);
        }
    }

    /// Moves every finished `tag="..."` out of the query and into `tags`.
    fn extract_tags(query: &mut String, tags: &mut Vec<String>) -> bool {
        let mut found = false;
        while let Some(start) = query.find("tag=\"") {
            let value_start = start + 5;
            let Some(len) = query[value_start..].find('"') else { break }; // wait for closing quote
            Self::add_tag(tags, &query[value_start..value_start + len]);
            query.replace_range(start..value_start + len + 1, "");
            found = true;
        }
        if found {
            *query = query.trim_start().to_string();
        }
        found
    }

    pub fn ui(
        &mut self, 
        ui: &mut Ui,
        filters_enabled: bool,
    ) {
        ui.vertical(|ui| {
            let width = ui.available_width().max(0.0);
            let full = Size::new(width, ui.available_height());
            let size = Self::fit_row(ui, full, width);
            ui.spacing_mut().item_spacing = vec2(size.row_gap, size.stack_gap);

            self.search_bar(ui, width, size);

            // one rect for the whole row, split so both controls stay inside it
            let (row, _) = ui.allocate_exact_size(vec2(width, size.height), Sense::hover());
            let sort_w = Self::sort_width(ui, size).min(row.width());
            let filter_w =
                Self::filter_width(ui, size).min((row.width() - sort_w - size.row_gap).max(0.0));

            let filter_rect = Rect::from_min_size(row.min, vec2(filter_w, size.height));
            let sort_rect = Rect::from_min_size(
                pos2(row.right() - sort_w, row.top()),
                vec2(sort_w, size.height),
            );
            if filters_enabled { self.filter_tabs(ui, filter_rect, size); }
            self.sort_dropdown(ui, sort_rect, size);
        });
    }
}

