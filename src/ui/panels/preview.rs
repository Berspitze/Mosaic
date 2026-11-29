use crate::ui::panels::Screen;

pub struct Preview {
    textures: Vec<egui::TextureHandle>,
    selected: Option<usize>,
    pub columns: usize,
    pub gap: f32,
}

impl Default for Preview {
    fn default() -> Self {
        Self {
            textures: Vec::new(),
            selected: None,
            columns: 4,
            gap: 8.0,
        }
    }
}

impl Preview {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces all textures.
    pub fn set_textures(&mut self, textures: Vec<egui::TextureHandle>) {
        self.textures = textures;
        self.selected = self.selected.filter(|&i| i < self.textures.len());
    }

    /// Appends textures (e.g. as they finish loading).
    pub fn add_textures(&mut self, textures: impl IntoIterator<Item = egui::TextureHandle>) {
        self.textures.extend(textures);
    }

    pub fn clear(&mut self) {
        self.textures.clear();
        self.selected = None;
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_texture(&self) -> Option<&egui::TextureHandle> {
        self.selected.and_then(|i| self.textures.get(i))
    }
}

impl Screen for Preview {
    fn ui(&mut self, ui: &mut egui::Ui) -> Vec<super::UiCommand> {
        let gap = self.gap;
        let cols = self.columns.max(1);

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ui.available_width();
            let col_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).max(1.0);

            // Layout: put each image in the shortest column
            let mut col_heights = vec![0.0f32; cols];
            let mut rects = Vec::with_capacity(self.textures.len());
            for tex in &self.textures {
                let size = tex.size_vec2();
                let h = col_w * size.y / size.x;
                let col = col_heights
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(i, _)| i)
                    .unwrap();
                let pos = egui::pos2(col as f32 * (col_w + gap), col_heights[col]);
                rects.push(egui::Rect::from_min_size(pos, egui::vec2(col_w, h)));
                col_heights[col] += h + gap;
            }

            let total_h = (col_heights.iter().cloned().fold(0.0, f32::max) - gap).max(0.0);
            let (area, _) =
                ui.allocate_exact_size(egui::vec2(width, total_h), egui::Sense::hover());

            // Paint + interact
            for (i, (tex, rect)) in self.textures.iter().zip(rects).enumerate() {
                let rect = rect.translate(area.min.to_vec2());
                if !ui.is_rect_visible(rect) {
                    continue;
                }

                let resp =
                    ui.interact(rect, ui.id().with(("preview_img", i)), egui::Sense::click());
                egui::Image::new(tex).paint_at(ui, rect);

                if resp.clicked() {
                    self.selected = Some(i);
                }

                let stroke = if self.selected == Some(i) {
                    Some(egui::Stroke::new(3.0, ui.visuals().selection.stroke.color))
                } else if resp.hovered() {
                    Some(egui::Stroke::new(1.5, ui.visuals().widgets.hovered.fg_stroke.color))
                } else {
                    None
                };
                if let Some(stroke) = stroke {
                    ui.painter()
                        .rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
                }
            }
        });

        return Vec::new();
    }
}
