use std::path::{Path, PathBuf};

use chrono::NaiveDate;


#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    VIDEO,
    IMAGE,
    ALBUM,
    NONE,
}

impl EntryType {
    pub fn to_string(&self) -> String {
        match self {
            EntryType::VIDEO => "video".into(),
            EntryType::IMAGE => "image".into(),
            EntryType::ALBUM => "album".into(),
            EntryType::NONE => "none".into(),
        }
    }

    pub fn from_string(s: &str) -> Self {
        match s {
            "video" => EntryType::VIDEO,
            "image" => EntryType::IMAGE,
            "album" => EntryType::ALBUM,
            _ => EntryType::NONE,
        }
    }

    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" => {
                Self::VIDEO
            }

            "jpg" | "jpeg" | "png" | "gif" | "webp" |
            "bmp" | "tiff" | "tif" | "avif" => {
                Self::IMAGE
            }

            _ => Self::NONE,
        }
    }
}

#[derive(Clone)]
pub struct Entry {
    pub id: i64,
    pub entry_type: EntryType,

    // core information
    pub path: PathBuf,
    pub description: Option<String>,
    pub file_size: i64,
    pub date_added: NaiveDate,

    // search information
    pub tags: Vec<String>,

    // viewing statistics
    pub total_views: i64,
    pub views_today: i64,
    pub view_history: Vec<(NaiveDate, i64)>,

    // rendering data
    pub texture_handle: Option<egui::TextureHandle>,
}

impl std::fmt::Debug for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Entry")
            // Add other fields here
            .field("texture_handle", &self.texture_handle.is_some())
            .finish()
    }
}

impl Entry {
    pub fn new(
        entry_type: EntryType,
        path: &Path,
    ) -> Self {

        return Self {
            id: 0,
            entry_type,
            path: path.to_path_buf(),
            description: Some(String::new()),
            file_size: 0,
            date_added: chrono::Local::now().date_naive(),
            tags: Vec::new(),
            total_views: 0,
            views_today: 0,
            view_history: Vec::new(),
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
