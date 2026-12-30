use std::collections::HashMap;
use std::sync::{Arc, Mutex};


#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum IconList {
    // nav icons
    DASHBOARD,
    IMAGES,
    CLOCK,
    HISTORY,
    HEART,
    TAGS,
    CATEGORIES,
    TIMELINE,
    SOURCE,
    COLLECTIONS,
    ADD_COLLECTION,
    STATISTICS,
    SETTINGS,

    // info icons
    GENERIC_FILE,
    INFO,
    CALENDAR,
    VIEWS,

    BACK,
    CHEVRON,
    SAVE,
}

impl IconList {
    pub fn svg(self) -> &'static [u8] {
        match self {
            IconList::DASHBOARD => include_bytes!("../../res/icons/dashboard.svg"),
            IconList::IMAGES => include_bytes!("../../res/icons/image.svg"),
            IconList::CLOCK => include_bytes!("../../res/icons/clock.svg"),
            IconList::HISTORY => include_bytes!("../../res/icons/history.svg"),
            IconList::HEART => include_bytes!("../../res/icons/heart.svg"),
            IconList::TAGS => include_bytes!("../../res/icons/tags.svg"),
            IconList::CATEGORIES => include_bytes!("../../res/icons/categories.svg"),
            IconList::TIMELINE => include_bytes!("../../res/icons/default.svg"),
            IconList::SOURCE => include_bytes!("../../res/icons/external_link.svg"),
            IconList::COLLECTIONS => include_bytes!("../../res/icons/database.svg"),
            IconList::ADD_COLLECTION => include_bytes!("../../res/icons/add_database.svg"),
            IconList::STATISTICS => include_bytes!("../../res/icons/statistics.svg"),
            IconList::SETTINGS => include_bytes!("../../res/icons/settings.svg"),

            IconList::GENERIC_FILE => include_bytes!("../../res/icons/generic_file.svg"),
            IconList::INFO => include_bytes!("../../res/icons/info.svg"),
            IconList::CALENDAR => include_bytes!("../../res/icons/calendar.svg"),
            IconList::VIEWS => include_bytes!("../../res/icons/views.svg"),

            IconList::BACK => include_bytes!("../../res/icons/default.svg"),
            IconList::CHEVRON => include_bytes!("../../res/icons/chevron_right.svg"),
            IconList::SAVE => include_bytes!("../../res/icons/save.svg"),
        }
    }
}

#[derive(Default)]
pub struct IconCache {
    textures: HashMap<IconList, egui::TextureHandle>,
}

impl IconCache {
    pub fn new(ctx: &egui::Context) -> Self {
        let mut cache = Self::default();

        let icons = [
            IconList::DASHBOARD,
            IconList::IMAGES,
            IconList::CLOCK,
            IconList::HISTORY,
            IconList::HEART,
            IconList::TAGS,
            IconList::CATEGORIES,
            IconList::TIMELINE,
            IconList::SOURCE,
            IconList::COLLECTIONS,
            IconList::ADD_COLLECTION,
            IconList::STATISTICS,
            IconList::SETTINGS,

            IconList::GENERIC_FILE,
            IconList::INFO,
            IconList::CALENDAR,
            IconList::VIEWS,

            IconList::BACK,
            IconList::CHEVRON,
            IconList::SAVE,
        ];

        for icon in icons {
            let texture = rasterize(ctx, icon, 128);
            cache.textures.insert(icon, texture);
        }

        cache
    }

    pub fn get(&self, icon: IconList) -> &egui::TextureHandle {
        &self.textures[&icon]
    }

    pub fn image(
        &self,
        icon: IconList,
        logical_size: f32,
    ) -> egui::Image<'static> {
        egui::Image::new(
            egui::load::SizedTexture::new(
                self.get(icon).id(),
                egui::vec2(logical_size, logical_size),
            )
        )
    }
}

fn rasterize(ctx: &egui::Context, icon: IconList, px: u32) -> egui::TextureHandle {
    let opt = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_data(icon.svg(), &opt, &resolvers)
        .expect("bad svg");
    let size = tree.size();

    // f32 zoom factor so the SVG fits inside a px x px square
    let scale = px as f32 / size.width().max(size.height());
    let dx = (px as f32 - size.width() * scale) / 2.0;
    let dy = (px as f32 - size.height() * scale) / 2.0;

    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px).unwrap();   // u32
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale)          // f32
            .post_translate(dx, dy),
        &mut pixmap.as_mut(),
    );

    let img = egui::ColorImage::from_rgba_premultiplied([px as usize; 2], pixmap.data());
    ctx.load_texture(format!("icon-{px}"), img, egui::TextureOptions::LINEAR)
}
