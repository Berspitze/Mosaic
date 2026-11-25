use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::database::entry::{Entry, EntryType};
use std::time::SystemTime;



/// Reference to directory that holds all entries in a collection dir
pub struct Collection {
    pub path: PathBuf,
    pub description: String,
    pub entries: Vec<Entry>,
    pub last_viewed: SystemTime,

    db_path: PathBuf,
    db: Connection,
}

impl Collection {
    pub fn new(
        path: &Path,
    ) -> Result<Self> {
        let files: Vec<PathBuf> = Self::get_files(path);
        let mut entries: Vec<Entry> = Vec::new();
        for i in files {
            println!("{:#?}", i);
            match i.extension().and_then(|ext| ext.to_str()) {
                Some("png") | Some("jpg") | Some("jpeg") => {
                    // Handle image
                    entries.push(Entry::new(EntryType::IMAGE, i.as_path()));
                }
                Some("mp4") => {
                    // Handle text
                    entries.push(Entry::new(EntryType::VIDEO, i.as_path()));
                }
                Some(ext) => {
                    println!("Extension not handled yet: {}", ext);
                }
                None => {
                    println!("No extension");
                }
            }
        }

        return Self {
            path: PathBuf::from(path),
            description,
            entries,
            last_viewed: SystemTime::now(),
        };
    }

    fn get_files(dir: &Path) -> Vec<PathBuf> {
        return std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                matches!(
                    p.extension().and_then(|e| e.to_str()),
                    Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "mp4")
                )
            })
            .collect();
    }
}
