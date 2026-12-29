use egui::MouseWheelSource::Unknown;

#[derive(Debug, Clone, PartialEq)]
pub enum EntryType {
    Image(ImageMetadata),
    Video(VideoMetadata),
    Album(AlbumMetadata),
    Unknown,
}

impl EntryType {
    pub fn to_string(&self) -> String {
        match self {
            Self::Image(data) => {
                format!("{} x {}", data.width, data.height)
            },
            Self::Video(data) => {
                format!("{}", data.duration)
            },
            Self::Album(data) => {
                format!("#{}", data.entry_count)
            },
            Self::Unknown => "Invalid".to_string(),
        }
    }


    pub fn to_type_string(&self) -> String {
        match self {
            Self::Image(_) => "image",
            Self::Video(_) => "video",
            Self::Album(_) => "album",
            Self::Unknown => "unknown",
        }.to_string()
    }

//     pub fn from_extension(ext: &str) -> Self {
//         match ext.to_ascii_lowercase().as_str() {
//             "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "avif" => Self::Image,
//             "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" => Self::Video,
//             _ => Self::Unknown,
//         }
//     }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub camera: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoMetadata {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub format: String,
    pub frame_rate: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlbumMetadata {
    pub entry_count: u32,
}

impl Default for EntryType {
    fn default() -> Self {
        return EntryType::Unknown;
    }
}
