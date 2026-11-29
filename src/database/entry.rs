use std::{fmt::format, path::{Path, PathBuf}};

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
pub enum EntryMetadata {
    Image { width: u32, height: u32 },
    Video { duration: std::time::Duration, },
    Album { total_entries: usize, },
    Unknown,
}

impl EntryMetadata {
    pub fn to_string(&self) -> String {
        match self {
            EntryMetadata::Image { width, height } => {
                return String::from(format!("{} x {}", width, height));
            },
            EntryMetadata::Video { duration } => {
                let total_seconds = duration.as_secs();

                let hours = total_seconds / 3600;
                let minutes = (total_seconds % 3600) / 60;
                let seconds = total_seconds % 60;

                if hours > 0 {
                    return format!("{hours}:{minutes:02}:{seconds:02}");
                } else {
                    return format!("{minutes}:{seconds:02}");
                }
            },
            EntryMetadata::Album { total_entries } => {
                return format!("Total Entries {}", total_entries);
            },
            EntryMetadata::Unknown => String::from("Unknown"),
        }
    }
}

pub struct Entry {
    pub id: i64,
    pub entry_type: EntryType,

    // core information
    pub path: PathBuf,
    pub description: Option<String>,
    pub metadata: EntryMetadata,
    pub date_added: NaiveDate,
    pub creator: String,
    pub source: String, // urls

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
            metadata: EntryMetadata::Unknown,
            date_added: chrono::Local::now().date_naive(),
            creator: String::new(),
            source: String::new(),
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
