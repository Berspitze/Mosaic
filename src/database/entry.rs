use std::path::{Path, PathBuf};

use image::EncodableLayout;


#[allow(non_camel_case_types)]
pub enum EntryType {
    VIDEO,
    IMAGE,
    ALBUM,
}

impl EntryType {
    pub fn to_string(&self) -> String {
        match self {
            EntryType::VIDEO => "Video".into(),
            EntryType::IMAGE => "Image".into(),
            EntryType::ALBUM => "Album".into(),
        }
    }
}

pub struct Entry {
    pub entry_type: EntryType,
    pub path: PathBuf,
    pub texture_handle: Option<egui::TextureHandle>,
}

impl Entry {
    pub fn new(
        entry_type: EntryType,
        path: &Path,
    ) -> Self {

        return Self {
            entry_type,
            path: PathBuf::from(path),
            texture_handle: None,
        };
    }

    pub fn load_texture(&mut self, path: &Path) -> anyhow::Result<()> {
        // let img = image::open(path)?.to_rgb8();
        // let size = [img.width() as usize, img.height() as usize];
        // let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());

        return Ok(());
    }
}
