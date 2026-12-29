use std::collections::HashMap;
use std::sync::{Arc, Mutex};


#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum IconList {
    DASHBOARD,
    IMAGES,
    CLOCK,
    HISTORY,
    HEART,
    TAGS,
    CATEGORIES,
    TIMELINE,
    ORIGIN,
    COLLECTIONS,
    FOLDERPLUS,
    STATISTICS,
    SETTINGS,
    BACK,
    CHEVRON,
}

impl IconList {
    pub fn svg(self) -> &'static [u8] {
        match self {
            // Self::DASHBOARD => include_bytes!("../../res/icons/dashboard.svg"),
            // Self::IMAGES => include_bytes!("../../res/icons/images.svg"),
            // Self::CLOCK => include_bytes!("../../res/icons/clock.svg"),
            // Self::HISTORY => include_bytes!("../../res/icons/history.svg"),
            // Self::HEART => include_bytes!("../../res/icons/heart.svg"),
            // Self::TAGS => include_bytes!("../../res/icons/tags.svg"),
            // Self::CATEGORIES => include_bytes!("../../res/icons/categories.svg"),
            // Self::TIMELINE => include_bytes!("../../res/icons/timeline.svg"),
            // Self::ORIGIN => include_bytes!("../../res/icons/origin.svg"),
            // Self::COLLECTIONS => include_bytes!("../../res/icons/collections.svg"),
            // Self::FOLDERPLUS => include_bytes!("../../res/icons/folder-plus.svg"),
            // Self::STATISTICS => include_bytes!("../../res/icons/statistics.svg"),
            // Self::SETTINGS => include_bytes!("../../res/icons/settings.svg"),
            // Self::BACK => include_bytes!("../../res/icons/back.svg"),
            // Self::CHEVRON => include_bytes!("../../res/icons/chevron.svg"),
            IconList::DASHBOARD => include_bytes!("../../res/icons/default.svg"),
            IconList::IMAGES => include_bytes!("../../res/icons/default.svg"),
            IconList::CLOCK => include_bytes!("../../res/icons/default.svg"),
            IconList::HISTORY => include_bytes!("../../res/icons/default.svg"),
            IconList::HEART => include_bytes!("../../res/icons/default.svg"),
            IconList::TAGS => include_bytes!("../../res/icons/default.svg"),
            IconList::CATEGORIES => include_bytes!("../../res/icons/default.svg"),
            IconList::TIMELINE => include_bytes!("../../res/icons/default.svg"),
            IconList::ORIGIN => include_bytes!("../../res/icons/default.svg"),
            IconList::COLLECTIONS => include_bytes!("../../res/icons/default.svg"),
            IconList::FOLDERPLUS => include_bytes!("../../res/icons/default.svg"),
            IconList::STATISTICS => include_bytes!("../../res/icons/default.svg"),
            IconList::SETTINGS => include_bytes!("../../res/icons/default.svg"),
            IconList::BACK => include_bytes!("../../res/icons/default.svg"),
            IconList::CHEVRON => include_bytes!("../../res/icons/default.svg"),
        }
    }
}

#[derive(Default)]
pub struct IconCache {
    // keyed by (icon, scale), miss then rasterize new img from sys files, 
    // else get handle
    textures: HashMap<(IconList, u32), egui::TextureHandle>,
}

impl IconCache {
    pub fn new(ctx: &egui::Context) -> IconCache {
        let mut cache: IconCache = IconCache::default();

        let _ = cache.image(&ctx, IconList::DASHBOARD, 20.0);
        let _ = cache.image(&ctx, IconList::IMAGES, 20.0);
        let _ = cache.image(&ctx, IconList::CLOCK, 20.0);
        let _ = cache.image(&ctx, IconList::HISTORY, 20.0);
        let _ = cache.image(&ctx, IconList::HEART, 20.0);
        let _ = cache.image(&ctx, IconList::TAGS, 20.0);
        let _ = cache.image(&ctx, IconList::CATEGORIES, 20.0);
        let _ = cache.image(&ctx, IconList::TIMELINE, 20.0);
        let _ = cache.image(&ctx, IconList::ORIGIN, 20.0);
        let _ = cache.image(&ctx, IconList::COLLECTIONS, 20.0);
        let _ = cache.image(&ctx, IconList::FOLDERPLUS, 20.0);
        let _ = cache.image(&ctx, IconList::STATISTICS, 20.0);
        let _ = cache.image(&ctx, IconList::SETTINGS, 20.0);
        let _ = cache.image(&ctx, IconList::BACK, 20.0);
        let _ = cache.image(&ctx, IconList::CHEVRON, 20.0);

        return cache;
    }

    pub fn get(
        &mut self, 
        ctx: &egui::Context, 
        icon: IconList, 
        logical_size: f32
    ) -> &egui::TextureHandle {
        let px = (logical_size * ctx.pixels_per_point()).round().max(1.0) as u32;
        self.textures
            .entry((icon, px))
            .or_insert_with(|| rasterize(ctx, icon, px))
    }

    pub fn image(
        &mut self, 
        ctx: &egui::Context, 
        icon: IconList, 
        logical_size: f32
    ) -> egui::Image<'static> {
        let tex = self.get(ctx, icon, logical_size);
        return egui::Image::new(egui::load::SizedTexture::new(
            tex.id(), 
            egui::vec2(logical_size, logical_size)
        ));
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
