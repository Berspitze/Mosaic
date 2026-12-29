pub enum EntryResources {
    Image(ImageResources),
    Video(VideoResources),
    Album(AlbumResources),
    None,
}

pub struct ImageResources {
    pub thumbnail: Option<egui::TextureHandle>,
    pub full_resolution: Option<egui::TextureHandle>,
}

pub struct VideoResources {
    pub thumbnail: Option<egui::TextureHandle>,
    pub preview: Option<egui::TextureHandle>,
}

pub struct AlbumResources {
    pub thumbnail: Option<egui::TextureHandle>,
    // Potentially cached cover texture.
}
