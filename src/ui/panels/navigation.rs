use std::{cell::RefCell, collections::{BTreeMap, BTreeSet}, default, path::PathBuf, rc::Rc, sync::Arc};

use eframe::egui::{
    vec2, Align2, FontId, Frame, Margin, Response, Sense,
};
use egui::{Align, Color32, CornerRadius, CursorIcon, Layout, RichText, Stroke, StrokeKind, TextFormat, collapsing_header::CollapsingState, include_image, pos2, text::LayoutJob, text_selection::visuals};

use crate::{media::{self, icons::{IconCache, IconList}}, ui::{Widget, panels::{Screen, widgets::Icon}, theme::Theme}};

#[allow(non_camel_case_types)]
#[derive(PartialEq, Eq, Copy, Clone)]
pub enum NavState {
    ALL_MEDIA,
    RECENTLY_ADDED,
    RECENTLY_VIEWED,
    FAVORITES,
    MANAGE_COLLECTIONS,
    OPEN_COLLECTION,
    STATISTICS,
    SETTINGS,
}

pub struct Navigation {
    theme: Arc<Theme>,
    icon_cache: Rc<RefCell<IconCache>>,

    tags: Vec<(String, usize)>,
    selected_tags: BTreeSet<usize>,

    creators: Vec<(String, usize)>,
    selected_creators: BTreeSet<usize>,

    origin: Vec<(String, usize)>,
    selected_origin: BTreeSet<usize>,

    tags_updated: bool,
    state_updated: bool,
    pub state: NavState,
    pub open_diff_collection: Option<PathBuf>,
    pub colapse: bool,
}

impl Navigation {
    pub fn new(
        theme: Arc<Theme>, 
        icon_cache: Rc<RefCell<IconCache>>,
    ) -> Self {
        return Self {
            theme,
            icon_cache,

            tags: vec![
                ("Photography".to_string(), 128),
                ("Wallpapers".to_string(), 56),
                ("Nature".to_string(), 32),
                ("Architecture".to_string(), 17),
                ("Videos".to_string(), 8),
            ],
            selected_tags: BTreeSet::new(),
            creators: vec![
                ("Veritasium".to_string(), 8),
                ("BotMan".to_string(), 8),
            ],
            selected_creators: BTreeSet::new(),
            origin: vec![
                ("Youtube".to_string(), 8),
                ("X".to_string(), 8),
            ],
            selected_origin: BTreeSet::new(),

            tags_updated: false,
            state_updated: false,
            state: NavState::ALL_MEDIA,
            open_diff_collection: None,
            colapse: false,
        };
    }

    /// returns new state
    pub fn consume_state(&mut self) -> Option<NavState> {
        if !self.state_updated {
            return None;
        }
        self.state_updated = false;

        return Some(self.state);
    }


    /// returns new tags
    pub fn consume_tags(&mut self) -> Option<Vec<String>> {
        let mut tags = Vec::new();

        if !self.tags_updated {
            return None;
        }
        self.tags_updated = false;
        
        for &i in &self.selected_tags {
            tags.push(self.tags[i].0.clone());
        }

        for &i in &self.selected_creators {
            tags.push(self.creators[i].0.clone());
        }


        for &i in &self.selected_origin {
            tags.push(self.origin[i].0.clone());
        }

        return Some(tags);
    }

    /// @param items holds name and count in abs left and abs left resepctively 
    /// @param active sorted list that should be saved from what this returns
    /// @return gives a list of i32 sorted of selected items
    fn selectable_section_items(
        ui: &mut egui::Ui,
        items: &Vec<(String, usize)>,
        active: &BTreeSet<usize>,
    ) -> BTreeSet<usize> {
        let mut selected: BTreeSet<usize> = active.clone();

        ui.vertical(|ui| {
            for (i, (name, count)) in items.iter().enumerate() {
                let on = selected.contains(&i);
                let width = ui.available_width();
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(width, 25.0),
                    egui::Sense::click(),
                );

                if response.clicked() {
                    if on {
                        selected.remove(&i);
                    } else {
                        selected.insert(i);
                    }
                }

                let painter = ui.painter();

                // Checkbox
                let box_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 13.0, rect.center().y),
                    egui::vec2(14.0, 14.0),
                );

                if on {
                    painter.rect_filled(
                        box_rect,
                        3.0,
                        ui.visuals().selection.bg_fill,
                    );

                    // Checkmark
                    let a = egui::pos2(box_rect.left() + 3.0, box_rect.center().y);
                    let b = egui::pos2(box_rect.center().x - 1.0, box_rect.bottom() - 3.0);
                    let c = egui::pos2(box_rect.right() - 2.5, box_rect.top() + 3.0);

                    let stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
                    painter.line_segment([a, b], stroke);
                    painter.line_segment([b, c], stroke);
                } else {
                    painter.rect_stroke(
                        box_rect,
                        3.0,
                        egui::Stroke::new(1.2, ui.visuals().weak_text_color()),
                        egui::StrokeKind::Inside,
                    );
                }

                // Tag name
                painter.text(
                    egui::pos2(rect.left() + 27.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    name,
                    egui::FontId::proportional(11.0),
                    ui.visuals().text_color(),
                );

                // Count
                painter.text(
                    egui::pos2(rect.right() - 10.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    count.to_string(),
                    egui::FontId::proportional(10.0),
                    ui.visuals().weak_text_color(),
                );
            }
        });

        return selected;
    }

    fn explore_group(
        &mut self,
        ui: &mut egui::Ui,
        icon: media::icons::IconList,
        title: &str,
        items: Vec<(String, usize)>,
        mut active: BTreeSet<usize>,
        height: f32,
    ) -> BTreeSet<usize> {
        let id = ui.make_persistent_id(("explore", title));
        let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);

        let response = self.nav_label(ui, title, icon, height, false);
        if response {
            state.toggle(ui);
        }
        
        state.show_body_unindented(ui, |ui| {
            active = Self::selectable_section_items(
                ui, 
                &items, 
                &active
            );
        });
        
        return active;
    }

    /// group of elements that can be collapsed
    fn section(
        ui: &mut egui::Ui, 
        theme: Arc<Theme>, 
        title: &str, 
        default_open: bool,
        body: impl FnOnce(&mut egui::Ui)
    ) {
        let id = ui.make_persistent_id(title);
        let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
     
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
        if response.clicked() {
            state.toggle(ui);
        }
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let color = if response.hovered() || response.has_focus() { 
            theme.colors.text
        } else { 
            theme.colors.text_muted 
        };

        // title
        ui.painter().text(
            pos2(rect.left() + Self::left_inset(rect.width()), rect.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(theme.typography.body),
            color,
        );
     
        // Chevron: points right when closed, down when open, animated.
        let angle = (state.openness(ui.ctx()) - 1.0) * std::f32::consts::FRAC_PI_2;
        let rot = egui::emath::Rot2::from_angle(angle);
        let center = pos2(rect.right() - 13.0, rect.center().y);
        let points = [vec2(-4.0, -2.0), vec2(0.0, 2.0), vec2(4.0, -2.0)]
            .map(|p| center + rot * p);
        ui.painter()
            .line(points.to_vec(), Stroke::new(1.5, color));
     
        state.show_body_unindented(ui, body);
    }

    /// App name and info for collection
    fn header(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();

        // dyn padding + layout
        let pad = Self::left_inset(width);
        let gap = (width * 0.04).clamp(8.0, 14.0);
        let logo_size = (width * 0.155).clamp(32.0, 46.0).round();
        let logo_icon_size = (logo_size * 0.52).round();
        let title_size = (width * 0.063).clamp(15.0, 19.0);
        let subtitle_size = (width * 0.039).clamp(9.5, 11.5);
        let chevron_size = (width * 0.06).clamp(14.0, 18.0).round();

        let (row, _) = ui.allocate_exact_size(vec2(width, logo_size), Sense::hover());
        if !ui.is_rect_visible(row) {
            return;
        }

        // colors
        let strong = ui.visuals().strong_text_color();
        let weak = ui.visuals().weak_text_color();
        let hover_fill = ui.visuals().widgets.hovered.bg_fill;
        let logo_fg = self.theme.colors.selection;
        let logo_bg = self.theme.colors.selection.gamma_multiply(0.3);

        // Mosaic logo, pinned left
        let logo = egui::Rect::from_min_size(
            pos2(row.left() + pad, row.top()),
            vec2(logo_size, logo_size),
        );
        ui.painter().rect_filled(
            logo,
            CornerRadius::same((logo_size * 0.29).round() as u8),
            logo_bg,
        );
        self.icon_cache
            .borrow_mut()
            .image(IconList::DASHBOARD, logo_icon_size)
            .tint(logo_fg)
            .paint_at(
                ui,
                egui::Rect::from_center_size(logo.center(), vec2(logo_icon_size, logo_icon_size)),
            );

        // Chevron button, pinned right
        let button = egui::Rect::from_center_size(
            pos2(row.right() - pad - chevron_size * 0.8, row.center().y),
            vec2(chevron_size * 1.6, chevron_size * 1.9),
        );
        let id = ui.make_persistent_id("header_chevron");
        let response = ui.interact(button, id, Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(button, 5.0, hover_fill);
        }
        self.icon_cache
            .borrow_mut()
            .image(IconList::CHEVRON, chevron_size)
            .tint(weak)
            .paint_at(
                ui,
                egui::Rect::from_center_size(button.center(), vec2(chevron_size, chevron_size)),
            );

        // title + sub title and truncation if needed
        let text_left = logo.right() + gap;
        let max_width = (button.left() - gap - text_left).max(0.0);
        let line = |text: &str, font: FontId, color: Color32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(max_width);
            ui.painter().layout_job(job)
        };
        let title = line("Mosaic", FontId::proportional(title_size), strong);
        let subtitle = line("MEDIA LIBRARY", FontId::proportional(subtitle_size), weak);

        let spacing = 1.0;
        let top = row.center().y - (title.size().y + spacing + subtitle.size().y) / 2.0;
        let subtitle_top = top + title.size().y + spacing;
        ui.painter().galley(pos2(text_left, top), title, strong);
        ui.painter().galley(pos2(text_left, subtitle_top), subtitle, weak);
    }

    /// layout for each interactive button
    fn nav_label(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        icon: media::icons::IconList,
        height: f32,
        active: bool,
    ) -> bool {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());

        if !ui.is_rect_visible(rect) {
            return response.clicked();
        }

        // colors
        let colors = &self.theme.colors;
        let fill = if active {
            colors.surface_raised
        } else if response.hovered() {
            colors.surface
        } else {
            colors.background
        };
        let fg = if active { colors.text_secondary } else { colors.text };
        let tint = colors.selection;

        // dyn layout
        let width = rect.width();
        let pad = Self::left_inset(width);
        let gap = (width * 0.03).clamp(6.0, 12.0);
        let icon_size = (width * 0.07).clamp(16.0, 22.0).round();
        let font_size = (width * 0.05).clamp(13.0, 15.0);

        // background
        ui.painter().rect_filled(rect, 7.0, fill);

        // icon
        let icon_rect = egui::Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y - icon_size / 2.0),
            vec2(icon_size, icon_size),
        );
        self.icon_cache
            .borrow_mut()
            .image(icon, icon_size)
            .tint(tint)
            .paint_at(ui, icon_rect);

        // label w/ truncation to fit in scope
        let text_left = icon_rect.right() + gap;
        let mut job = egui::text::LayoutJob::simple_singleline(
            name.to_owned(),
            FontId::proportional(font_size),
            fg,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(
            (rect.right() - pad - text_left).max(0.0),
        );
        let galley = ui.painter().layout_job(job);
        let text_pos = pos2(text_left, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, fg);

        return response.clicked();
    }

    // helpers for positioning

    fn left_inset(_width: f32) -> f32 {
        // (width * 0.005).clamp(0.5, 4.0).round()
        6.0
    }
}

impl Screen for Navigation {
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        ui.spacing_mut().button_padding = vec2(0.0, 0.0);

        let width = ui.available_width();

        egui::Frame::new()
            .inner_margin(Margin {
                left: 1,
                right: 1,
                top: 0,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.add_space(8.0);
                self.header(ui);

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(6.0);

                let nav_item_height = 30.0;
                let footer_height = 75.0;
                let scroll_height = (ui.available_height() - footer_height).max(0.0);

                egui::ScrollArea::vertical()
                    .id_salt("navigation_scroll")
                    .max_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let item_width = ui.available_width();
                        let item_size = vec2(item_width, nav_item_height);
                        let icon_size = (item_width * 0.07).clamp(16.0, 22.0).round();

                        let margin = Margin {
                            left: Self::left_inset(item_width) as i8,
                            ..Default::default()
                        };

                        // Library
                        Self::section(
                            ui,
                            self.theme.clone(),
                            "Library",
                            true,
                            |ui| {
                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "All Media",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::IMAGES,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::ALL_MEDIA),
                                )).clicked() {
                                    self.state = NavState::ALL_MEDIA;
                                    self.state_updated = true;
                                }

                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "Recently Added",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::CLOCK,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::RECENTLY_ADDED),
                                )).clicked() {
                                    self.state = NavState::RECENTLY_ADDED;
                                    self.state_updated = true;
                                }

                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "Recently Viewed",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::HISTORY,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::RECENTLY_VIEWED),
                                )).clicked() {
                                    self.state = NavState::RECENTLY_VIEWED;
                                    self.state_updated = true;
                                }

                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "Favorites",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::HEART,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::FAVORITES),
                                )).clicked() {
                                    self.state = NavState::FAVORITES;
                                    self.state_updated = true;
                                }
                            },
                        );

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // Explore
                        Self::section(
                            ui,
                            self.theme.clone(),
                            "Explore",
                            true,
                            |ui| {
                                let original = self.selected_tags.clone();
                                let updated = self.explore_group(
                                    ui,
                                    IconList::TAGS,
                                    "Tags",
                                    self.tags.clone(),
                                    self.selected_tags.clone(),
                                    nav_item_height,
                                );

                                if original != updated {
                                    self.tags_updated = true;
                                    self.selected_tags = updated;
                                }

                                let original = self.selected_creators.clone();
                                let updated = self.explore_group(
                                    ui,
                                    IconList::CATEGORIES,
                                    "Creators",
                                    self.creators.clone(),
                                    self.selected_creators.clone(),
                                    nav_item_height,
                                );

                                if original != updated {
                                    self.tags_updated = true;
                                    self.selected_creators = updated;
                                }

                                let original = self.selected_origin.clone();
                                let updated = self.explore_group(
                                    ui,
                                    IconList::SOURCE,
                                    "Origin",
                                    self.origin.clone(),
                                    self.selected_origin.clone(),
                                    nav_item_height,
                                );

                                if original != updated {
                                    self.tags_updated = true;
                                    self.selected_origin = updated;
                                }
                            },
                        );

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // Collections
                        Self::section(
                            ui,
                            self.theme.clone(),
                            "Collections",
                            true,
                            |ui| {
                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "Manage Collections",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::COLLECTIONS,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::MANAGE_COLLECTIONS),
                                )).clicked() {
                                    self.state = NavState::MANAGE_COLLECTIONS;
                                    self.state_updated = true;
                                }

                                if ui.add(Widget::IconLabel::new(
                                    &self.theme,
                                    "Open Collection",
                                    self.icon_cache.borrow_mut().get(
                                        IconList::ADD_COLLECTION,
                                    ),
                                    item_size,
                                    margin,
                                    Some(self.state == NavState::OPEN_COLLECTION),
                                )).clicked() {
                                    self.state = NavState::OPEN_COLLECTION;
                                    self.state_updated = true;
                                }
                            },
                        );
                    });

                // Footer
                ui.allocate_ui_with_layout(
                    vec2(width, footer_height),
                    Layout::bottom_up(Align::Min),
                    |ui| {
                        let item_width = ui.available_width();
                        let item_size = vec2(item_width, 30.0);
                        let icon_size = (item_width * 0.07).clamp(16.0, 22.0).round();

                        let margin = Margin {
                            left: Self::left_inset(item_width) as i8,
                            ..Default::default()
                        };

                        if ui.add(Widget::IconLabel::new(
                            &self.theme,
                            "Settings",
                            self.icon_cache.borrow_mut().get(
                                IconList::SETTINGS,
                            ),
                            item_size,
                            margin,
                            Some(self.state == NavState::SETTINGS),
                        )).clicked() {
                            self.state = NavState::SETTINGS;
                            self.state_updated = true;
                        }

                        if ui.add(Widget::IconLabel::new(
                            &self.theme,
                            "Statistics",
                            self.icon_cache.borrow_mut().get(
                                IconList::STATISTICS,
                            ),
                            item_size,
                            margin,
                            Some(self.state == NavState::STATISTICS),
                        )).clicked() {
                            self.state = NavState::STATISTICS;
                            self.state_updated = true;
                        }

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                    },
                );
            });
    }
}
